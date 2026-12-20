# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.950948 | 4.878455 | 4.593243 | 0.002808 | 0.002730 | 0.002948 |
| basic_parser.test | RUN | 5.567831 | 120.968689 | 75.975671 | 0.475123 | 0.196002 | 0.686977 |
| conversion.test | RUN | 0.670383 | 1.871484 | 2.351816 | 0.001718 | 0.001399 | 0.001805 |
| doc_background.test | RUN | 0.611891 | 1.760769 | 2.326917 | 0.001874 | 0.001834 | 0.001646 |
| doc_forward_conversion.test | RUN | 0.700597 | 2.055150 | 2.578180 | 0.001882 | 0.001293 | 0.001930 |
| doc_parsing.test | RUN | 0.697104 | 1.977881 | 2.357517 | 0.001982 | 0.001872 | 0.001856 |
| doc_quick_look.test | RUN | 0.917832 | 2.440707 | 3.264929 | 0.001649 | 0.001605 | 0.001850 |
| doc_serializing.test | RUN | 0.640903 | 1.784081 | 2.222779 | 0.001878 | 0.001720 | 0.001667 |
| doc_storage_ptr.test | RUN | 0.656051 | 1.701386 | 2.228195 | 0.001840 | 0.001780 | 0.001794 |
| doc_uses_allocator.test | RUN | 0.659898 | 1.873689 | 2.172194 | 0.002034 | 0.001845 | 0.001893 |
| doc_using_numbers.test | RUN | 0.713392 | 1.856873 | 2.457136 | 0.001698 | 0.001929 | 0.001794 |
| double.test | RUN | 0.782246 | 3.036869 | 2.847467 | 1.389345 | 1.348597 | 1.452618 |
| error.test | RUN | 0.546303 | 1.695163 | 1.685991 | 0.001906 | 0.001731 | 0.001715 |
| fwd.test | RUN | 0.625454 | 1.713902 | 2.091254 | 0.001781 | 0.001740 | 0.001760 |
| json.test | RUN | 0.664388 | 1.995788 | 2.413389 | 0.001743 | 0.001878 | 0.001889 |
| kind.test | RUN | 0.482961 | 1.659703 | 1.687168 | 0.001932 | 0.001958 | 0.001762 |
| memory_resource.test | RUN | 0.702748 | 2.022917 | 2.501642 | 0.001585 | 0.001887 | 0.001837 |
| monotonic_resource.test | RUN | 0.655793 | 2.008035 | 2.110856 | 0.002634 | 0.002532 | 0.002587 |
| natvis.test | RUN | 0.659737 | 1.919836 | 2.165669 | 0.001864 | 0.001898 | 0.001866 |
| null_resource.test | RUN | 0.526676 | 1.550187 | 1.794795 | 0.001844 | 0.001967 | 0.001862 |
| object.test | RUN | 1.113767 | 5.666323 | 4.860775 | 0.006417 | 0.005660 | 0.006841 |
| parse.test | RUN | 0.720473 | 2.872952 | 2.718378 | 0.002269 | 0.002416 | 0.002634 |
| parser.test | RUN | 0.682839 | 2.456856 | 2.502708 | 0.002079 | 0.002134 | 0.001824 |
| pilfer.test | RUN | 0.361793 | 1.122439 | 1.075776 | 0.001590 | 0.001806 | 0.001822 |
| pointer.test | RUN | 0.789050 | 3.348411 | 3.251141 | 0.002094 | 0.002084 | 0.002153 |
| result_for.test | RUN | 0.662019 | 2.020697 | 2.209970 | 0.001697 | 0.001896 | 0.001818 |
| serialize.test | RUN | 0.650023 | 2.040779 | 2.163930 | 0.001930 | 0.001966 | 0.001854 |
| serializer.test | RUN | 1.055273 | 5.899353 | 5.325823 | 0.002741 | 0.002959 | 0.002730 |
| snippets.test | RUN | 1.715644 | 8.177307 | 7.516368 | 0.001945 | 0.002177 | 0.002185 |
| static_resource.test | RUN | 0.646516 | 1.834057 | 2.136434 | 0.002124 | 0.001930 | 0.001896 |
| storage_ptr.test | RUN | 0.726377 | 1.925379 | 2.288834 | 0.002022 | 0.001798 | 0.001712 |
| stream_parser.test | RUN | 0.806543 | 3.484521 | 2.932919 | 0.090680 | 0.123140 | 0.082103 |
| string.test | RUN | 1.444123 | 8.719248 | 8.093582 | 0.002892 | 0.002467 | 0.002911 |
| string_view.test | RUN | 0.405717 | 1.188923 | 1.100218 | 0.001583 | 0.001833 | 0.001729 |
| value.test | RUN | 1.340595 | 8.869907 | 6.804990 | 0.003759 | 0.003069 | 0.004148 |
| value_from.test | RUN | 1.307165 | 5.847570 | 5.454000 | 0.001919 | 0.002180 | 0.002114 |
| value_stack.test | RUN | 0.656845 | 1.799343 | 2.050000 | 0.001858 | 0.001837 | 0.001878 |
| value_to.test | RUN | 2.974533 | 17.660936 | 15.406414 | 0.003287 | 0.003199 | 0.003093 |
| value_ref.test | RUN | 0.747262 | 2.491143 | 2.641945 | 0.002004 | 0.001924 | 0.001728 |
| utf8.test | RUN | 0.538941 | 1.670824 | 1.813367 | 0.001826 | 0.001910 | 0.001597 |
| visit.test | RUN | 0.726596 | 2.621187 | 2.498603 | 0.001800 | 0.002002 | 0.001849 |
| d2s_intrinsics_test.test | RUN | 0.540672 | 1.652225 | 1.730914 | 0.001888 | 0.001874 | 0.001724 |
| d2s_table_test.test | RUN | 0.548416 | 1.751232 | 1.857632 | 0.001894 | 0.001932 | 0.002003 |
| d2s_test.test | RUN | 0.589117 | 2.132471 | 2.129327 | 0.001974 | 0.001969 | 0.002017 |
| parse_into.test | RUN | 19.935113 | 147.282642 | 91.281669 | 0.003154 | 0.002935 | 0.002812 |
| limits.test | RUN | 2.278019 | 12.509047 | 9.881089 | 0.002024 | 0.002136 | 0.001992 |
| header_only.test | RUN | 1.542296 | 9.515571 | 7.316055 | 0.001768 | 0.001753 | 0.001782 |
| no_exceptions.test | RUN | 2.129620 | 10.934769 | 9.348829 | 0.001951 | 0.001952 | 0.001889 |
| intrusive_macros.test | RUN | 1.779600 | 10.742631 | 7.370369 | 0.001585 | 0.001704 | 0.001813 |
| _gdb-printers.test | RUN | 0.322545 | 0.740615 | 0.989136 | 0.185184 | 0.216175 | 0.218493 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.913× | 0.910×, 0.916× | 0.978× |
| clang | 1.120× | 1.122×, 1.118× | 0.979× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001633s | 0.001482s | 0.001622s | byte equality observed |
| basic_parser.test | 1 | 0.309982s | 0.213354s | 0.446051s | native test oracle; output varies |
| conversion.test | 10 | 0.000946s | 0.000955s | 0.000956s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000946s | 0.000971s | 0.000963s | byte equality observed |
| d2s_table_test.test | 10 | 0.000960s | 0.000978s | 0.000979s | byte equality observed |
| d2s_test.test | 10 | 0.001027s | 0.001043s | 0.001028s | byte equality observed |
| doc_background.test | 10 | 0.000969s | 0.000962s | 0.000964s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000985s | 0.001013s | 0.001017s | byte equality observed |
| doc_parsing.test | 10 | 0.001000s | 0.001003s | 0.001011s | byte equality observed |
| doc_quick_look.test | 10 | 0.000978s | 0.000983s | 0.001004s | byte equality observed |
| doc_serializing.test | 10 | 0.000977s | 0.000966s | 0.000967s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000999s | 0.001000s | 0.000989s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000986s | 0.000975s | 0.001011s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001004s | 0.000989s | 0.000969s | byte equality observed |
| double.test | 1 | 0.861416s | 0.826716s | 0.881815s | native test oracle; output varies |
| error.test | 10 | 0.001051s | 0.001005s | 0.001035s | byte equality observed |
| fwd.test | 10 | 0.000963s | 0.000951s | 0.000967s | byte equality observed |
| header_only.test | 10 | 0.000943s | 0.000963s | 0.000921s | byte equality observed |
| intrusive_macros.test | 10 | 0.001004s | 0.000996s | 0.000968s | byte equality observed |
| json.test | 10 | 0.000983s | 0.000981s | 0.000973s | byte equality observed |
| kind.test | 10 | 0.001003s | 0.001007s | 0.000987s | byte equality observed |
| limits.test | 10 | 0.001169s | 0.001160s | 0.001156s | byte equality observed |
| memory_resource.test | 10 | 0.001000s | 0.001000s | 0.000984s | byte equality observed |
| monotonic_resource.test | 10 | 0.001440s | 0.001323s | 0.001368s | byte equality observed |
| natvis.test | 10 | 0.001005s | 0.001013s | 0.000994s | byte equality observed |
| no_exceptions.test | 10 | 0.001001s | 0.001004s | 0.000982s | byte equality observed |
| null_resource.test | 10 | 0.001014s | 0.001028s | 0.001041s | byte equality observed |
| object.test | 5 | 0.003756s | 0.003204s | 0.003821s | native test oracle; output varies |
| parse.test | 10 | 0.001408s | 0.001382s | 0.001406s | byte equality observed |
| parse_into.test | 7 | 0.002241s | 0.002153s | 0.002092s | native test oracle; output varies |
| parser.test | 10 | 0.001104s | 0.001091s | 0.001125s | byte equality observed |
| pilfer.test | 10 | 0.000960s | 0.000974s | 0.000989s | byte equality observed |
| pointer.test | 10 | 0.001152s | 0.001144s | 0.001158s | byte equality observed |
| result_for.test | 10 | 0.000967s | 0.000963s | 0.000988s | byte equality observed |
| serialize.test | 10 | 0.001023s | 0.001013s | 0.001036s | byte equality observed |
| serializer.test | 9 | 0.001614s | 0.001630s | 0.001636s | byte equality observed |
| snippets.test | 10 | 0.001172s | 0.001144s | 0.001158s | byte equality observed |
| static_resource.test | 10 | 0.001045s | 0.001037s | 0.001040s | byte equality observed |
| storage_ptr.test | 10 | 0.001046s | 0.001007s | 0.001016s | byte equality observed |
| stream_parser.test | 1 | 0.050063s | 0.064821s | 0.046284s | native test oracle; output varies |
| string.test | 9 | 0.001630s | 0.001466s | 0.001633s | byte equality observed |
| string_view.test | 10 | 0.000957s | 0.000976s | 0.000974s | byte equality observed |
| utf8.test | 10 | 0.000977s | 0.000992s | 0.000971s | byte equality observed |
| value.test | 9 | 0.002031s | 0.001905s | 0.002298s | native test oracle; output varies |
| value_from.test | 10 | 0.001140s | 0.001142s | 0.001128s | byte equality observed |
| value_ref.test | 10 | 0.001019s | 0.001024s | 0.001018s | byte equality observed |
| value_stack.test | 10 | 0.001018s | 0.001006s | 0.000995s | byte equality observed |
| value_to.test | 8 | 0.001735s | 0.001706s | 0.001757s | native test oracle; output varies |
| visit.test | 10 | 0.001005s | 0.001013s | 0.000975s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
