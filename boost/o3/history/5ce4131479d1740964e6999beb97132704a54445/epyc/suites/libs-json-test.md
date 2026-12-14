# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.284346 | 6.609677 | 6.913271 | 0.003519 | 0.003420 | 0.003617 |
| basic_parser.test | RUN | 6.729026 | 146.869679 | 101.360664 | 0.842437 | 0.279042 | 1.106206 |
| conversion.test | RUN | 0.953750 | 2.492733 | 3.568444 | 0.001882 | 0.001973 | 0.002200 |
| doc_background.test | RUN | 0.921265 | 2.547011 | 3.531015 | 0.002118 | 0.002353 | 0.002090 |
| doc_forward_conversion.test | RUN | 0.919752 | 2.957425 | 3.995667 | 0.002014 | 0.001934 | 0.002134 |
| doc_parsing.test | RUN | 0.936421 | 2.725793 | 3.706353 | 0.002232 | 0.002026 | 0.002189 |
| doc_quick_look.test | RUN | 1.179958 | 3.331438 | 5.039998 | 0.001897 | 0.002093 | 0.002136 |
| doc_serializing.test | RUN | 0.865876 | 2.355154 | 3.473100 | 0.002086 | 0.001956 | 0.002180 |
| doc_storage_ptr.test | RUN | 0.858598 | 2.550527 | 3.401859 | 0.001800 | 0.002139 | 0.002222 |
| doc_uses_allocator.test | RUN | 0.857685 | 2.336204 | 3.447388 | 0.002086 | 0.002136 | 0.002186 |
| doc_using_numbers.test | RUN | 0.954783 | 2.448162 | 3.774753 | 0.001995 | 0.002202 | 0.002014 |
| double.test | RUN | 0.989438 | 4.213072 | 4.555009 | 2.027169 | 1.859037 | 2.124940 |
| error.test | RUN | 0.708835 | 2.257464 | 2.773993 | 0.002107 | 0.002251 | 0.002000 |
| fwd.test | RUN | 0.815781 | 2.415421 | 3.186083 | 0.001652 | 0.002242 | 0.001742 |
| json.test | RUN | 0.830084 | 2.920885 | 3.948533 | 0.001874 | 0.002080 | 0.002085 |
| kind.test | RUN | 0.638228 | 2.141926 | 2.777211 | 0.001987 | 0.002356 | 0.002184 |
| memory_resource.test | RUN | 0.936035 | 2.850171 | 3.606081 | 0.002154 | 0.002182 | 0.002280 |
| monotonic_resource.test | RUN | 0.874788 | 2.624773 | 3.366919 | 0.003007 | 0.002794 | 0.003042 |
| natvis.test | RUN | 0.891852 | 2.637815 | 3.338248 | 0.002124 | 0.002218 | 0.002183 |
| null_resource.test | RUN | 0.756653 | 2.263091 | 2.852775 | 0.001892 | 0.002360 | 0.002179 |
| object.test | RUN | 1.444242 | 7.678594 | 7.235091 | 0.008969 | 0.007619 | 0.007864 |
| parse.test | RUN | 0.975356 | 3.943924 | 4.173894 | 0.002655 | 0.002866 | 0.003063 |
| parser.test | RUN | 0.917914 | 3.338215 | 3.854291 | 0.002412 | 0.002314 | 0.002256 |
| pilfer.test | RUN | 0.486825 | 1.540376 | 1.808771 | 0.001898 | 0.002062 | 0.001940 |
| pointer.test | RUN | 1.049570 | 4.470938 | 4.716540 | 0.002146 | 0.002542 | 0.002396 |
| result_for.test | RUN | 0.908991 | 2.688997 | 3.439799 | 0.001789 | 0.002080 | 0.002169 |
| serialize.test | RUN | 0.911093 | 2.812636 | 3.434187 | 0.002131 | 0.002418 | 0.002194 |
| serializer.test | RUN | 1.371910 | 7.842806 | 7.903072 | 0.003431 | 0.003708 | 0.003388 |
| snippets.test | RUN | 2.183535 | 10.884384 | 10.982901 | 0.002578 | 0.001853 | 0.002701 |
| static_resource.test | RUN | 0.887633 | 2.622671 | 3.214246 | 0.002278 | 0.002254 | 0.001912 |
| storage_ptr.test | RUN | 0.883992 | 2.755228 | 3.338214 | 0.002252 | 0.002042 | 0.002394 |
| stream_parser.test | RUN | 1.080007 | 4.674692 | 4.282670 | 0.129389 | 0.171543 | 0.112125 |
| string.test | RUN | 1.862268 | 11.225376 | 11.645422 | 0.002768 | 0.002950 | 0.003182 |
| string_view.test | RUN | 0.546347 | 1.652148 | 1.723512 | 0.002200 | 0.002177 | 0.001942 |
| value.test | RUN | 1.784983 | 12.955068 | 9.965789 | 0.004424 | 0.003593 | 0.005616 |
| value_from.test | RUN | 1.698139 | 7.110641 | 8.071453 | 0.002426 | 0.002381 | 0.002562 |
| value_stack.test | RUN | 0.867142 | 2.300767 | 3.270921 | 0.002158 | 0.002166 | 0.002219 |
| value_to.test | RUN | 3.820537 | 22.503815 | 21.779072 | 0.003840 | 0.004026 | 0.004104 |
| value_ref.test | RUN | 1.011149 | 3.451955 | 4.225424 | 0.002248 | 0.002324 | 0.002273 |
| utf8.test | RUN | 0.783663 | 2.042212 | 2.955145 | 0.002113 | 0.001984 | 0.002210 |
| visit.test | RUN | 0.994476 | 3.401704 | 3.685535 | 0.002017 | 0.002171 | 0.002170 |
| d2s_intrinsics_test.test | RUN | 0.741648 | 2.164071 | 2.713477 | 0.002074 | 0.002196 | 0.002206 |
| d2s_table_test.test | RUN | 0.734039 | 2.411910 | 2.589723 | 0.002023 | 0.002154 | 0.002072 |
| d2s_test.test | RUN | 0.802379 | 2.948348 | 3.020974 | 0.002204 | 0.002285 | 0.002306 |
| parse_into.test | RUN | 21.681575 | 183.181122 | 121.147011 | 0.003355 | 0.003232 | 0.003078 |
| limits.test | RUN | 2.871651 | 17.130659 | 14.149483 | 0.002662 | 0.002594 | 0.002491 |
| header_only.test | RUN | 1.954481 | 12.571363 | 10.323432 | 0.001951 | 0.001935 | 0.002146 |
| no_exceptions.test | RUN | 2.742539 | 14.529636 | 13.537820 | 0.002052 | 0.002268 | 0.002261 |
| intrusive_macros.test | RUN | 2.294589 | 13.709385 | 11.872387 | 0.002024 | 0.001982 | 0.002020 |
| _gdb-printers.test | RUN | 0.401155 | 1.081823 | 1.657818 | 0.238250 | 0.377299 | 0.258054 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.898× | 0.884×, 0.913× | 1.024× |
| clang | 1.068× | 1.076×, 1.061× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 9 | 0.002028s | 0.001807s | 0.001944s | native test oracle; output varies |
| basic_parser.test | 1 | 0.492399s | 0.297897s | 0.652017s | native test oracle; output varies |
| conversion.test | 10 | 0.001155s | 0.001122s | 0.001133s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001134s | 0.001129s | 0.001122s | byte equality observed |
| d2s_table_test.test | 10 | 0.001152s | 0.001172s | 0.001139s | byte equality observed |
| d2s_test.test | 10 | 0.001225s | 0.001223s | 0.001184s | byte equality observed |
| doc_background.test | 10 | 0.001160s | 0.001150s | 0.001118s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001177s | 0.001209s | 0.001166s | byte equality observed |
| doc_parsing.test | 10 | 0.001200s | 0.001203s | 0.001174s | byte equality observed |
| doc_quick_look.test | 10 | 0.001162s | 0.001188s | 0.001156s | byte equality observed |
| doc_serializing.test | 10 | 0.001153s | 0.001149s | 0.001124s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001149s | 0.001194s | 0.001150s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001154s | 0.001162s | 0.001133s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001163s | 0.001167s | 0.001143s | byte equality observed |
| double.test | 1 | 1.170198s | 1.180621s | 1.163464s | native test oracle; output varies |
| error.test | 10 | 0.001269s | 0.001228s | 0.001241s | byte equality observed |
| fwd.test | 10 | 0.001160s | 0.001144s | 0.001152s | byte equality observed |
| header_only.test | 10 | 0.001143s | 0.001120s | 0.001134s | byte equality observed |
| intrusive_macros.test | 10 | 0.001209s | 0.001189s | 0.001183s | byte equality observed |
| json.test | 10 | 0.001175s | 0.001152s | 0.001196s | byte equality observed |
| kind.test | 10 | 0.001208s | 0.001184s | 0.001199s | byte equality observed |
| limits.test | 10 | 0.001397s | 0.001373s | 0.001383s | byte equality observed |
| memory_resource.test | 10 | 0.001200s | 0.001245s | 0.001185s | byte equality observed |
| monotonic_resource.test | 10 | 0.001730s | 0.001552s | 0.001664s | native test oracle; output varies |
| natvis.test | 10 | 0.001202s | 0.001205s | 0.001211s | byte equality observed |
| no_exceptions.test | 10 | 0.001193s | 0.001193s | 0.001189s | byte equality observed |
| null_resource.test | 10 | 0.001218s | 0.001217s | 0.001199s | byte equality observed |
| object.test | 4 | 0.004943s | 0.004002s | 0.004814s | native test oracle; output varies |
| parse.test | 10 | 0.001651s | 0.001648s | 0.001641s | byte equality observed |
| parse_into.test | 7 | 0.002636s | 0.002508s | 0.002414s | native test oracle; output varies |
| parser.test | 10 | 0.001315s | 0.001282s | 0.001312s | byte equality observed |
| pilfer.test | 10 | 0.001158s | 0.001126s | 0.001151s | byte equality observed |
| pointer.test | 10 | 0.001383s | 0.001334s | 0.001402s | byte equality observed |
| result_for.test | 10 | 0.001148s | 0.001128s | 0.001171s | byte equality observed |
| serialize.test | 10 | 0.001209s | 0.001205s | 0.001203s | byte equality observed |
| serializer.test | 9 | 0.001967s | 0.001942s | 0.001946s | native test oracle; output varies |
| snippets.test | 10 | 0.001391s | 0.001347s | 0.001371s | byte equality observed |
| static_resource.test | 10 | 0.001253s | 0.001262s | 0.001233s | byte equality observed |
| storage_ptr.test | 10 | 0.001223s | 0.001228s | 0.001214s | byte equality observed |
| stream_parser.test | 1 | 0.080306s | 0.078089s | 0.056926s | native test oracle; output varies |
| string.test | 9 | 0.001982s | 0.001699s | 0.001931s | native test oracle; output varies |
| string_view.test | 10 | 0.001152s | 0.001159s | 0.001155s | byte equality observed |
| utf8.test | 10 | 0.001159s | 0.001163s | 0.001162s | byte equality observed |
| value.test | 7 | 0.002584s | 0.002341s | 0.002910s | byte equality observed |
| value_from.test | 10 | 0.001362s | 0.001376s | 0.001374s | byte equality observed |
| value_ref.test | 10 | 0.001224s | 0.001238s | 0.001215s | byte equality observed |
| value_stack.test | 10 | 0.001189s | 0.001189s | 0.001190s | byte equality observed |
| value_to.test | 9 | 0.002140s | 0.002096s | 0.002107s | native test oracle; output varies |
| visit.test | 10 | 0.001192s | 0.001183s | 0.001177s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
