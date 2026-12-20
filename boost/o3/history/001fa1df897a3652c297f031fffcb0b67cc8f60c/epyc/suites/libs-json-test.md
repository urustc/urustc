# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.289680 | 6.726944 | 7.020516 | 0.003662 | 0.002851 | 0.003598 |
| basic_parser.test | RUN | 7.523973 | 160.142879 | 109.766517 | 0.724293 | 0.275868 | 1.079762 |
| conversion.test | RUN | 0.972969 | 2.603438 | 3.693249 | 0.002134 | 0.002256 | 0.002276 |
| doc_background.test | RUN | 0.943999 | 2.603958 | 3.613056 | 0.002238 | 0.002071 | 0.002458 |
| doc_forward_conversion.test | RUN | 0.953113 | 2.940701 | 4.012662 | 0.002085 | 0.002389 | 0.002207 |
| doc_parsing.test | RUN | 0.968046 | 2.730876 | 3.638081 | 0.002275 | 0.002271 | 0.002310 |
| doc_quick_look.test | RUN | 1.243758 | 3.398283 | 5.125297 | 0.001885 | 0.002102 | 0.002126 |
| doc_serializing.test | RUN | 0.894901 | 2.448201 | 3.551294 | 0.002116 | 0.002256 | 0.002196 |
| doc_storage_ptr.test | RUN | 0.878555 | 2.425847 | 3.446066 | 0.001855 | 0.002008 | 0.002176 |
| doc_uses_allocator.test | RUN | 0.868329 | 2.513627 | 3.463231 | 0.002164 | 0.002014 | 0.002124 |
| doc_using_numbers.test | RUN | 0.940250 | 2.627323 | 3.823154 | 0.002164 | 0.002292 | 0.002195 |
| double.test | RUN | 1.064071 | 4.103075 | 4.578054 | 1.999193 | 1.655999 | 2.157128 |
| error.test | RUN | 0.718064 | 2.495772 | 2.840266 | 0.002194 | 0.002072 | 0.002016 |
| fwd.test | RUN | 0.835149 | 2.643068 | 3.150054 | 0.002124 | 0.002219 | 0.001908 |
| json.test | RUN | 0.899670 | 2.882229 | 4.051396 | 0.002140 | 0.002163 | 0.002284 |
| kind.test | RUN | 0.722020 | 2.322408 | 2.783357 | 0.002158 | 0.002359 | 0.002073 |
| memory_resource.test | RUN | 0.947479 | 2.811098 | 3.608921 | 0.002186 | 0.002360 | 0.002213 |
| monotonic_resource.test | RUN | 0.903798 | 2.748458 | 3.447298 | 0.003316 | 0.002787 | 0.003093 |
| natvis.test | RUN | 0.909649 | 2.772106 | 3.342112 | 0.002232 | 0.002382 | 0.002025 |
| null_resource.test | RUN | 0.728895 | 2.201940 | 2.903581 | 0.002202 | 0.002346 | 0.002411 |
| object.test | RUN | 1.516693 | 7.899827 | 7.391730 | 0.008792 | 0.007625 | 0.007581 |
| parse.test | RUN | 0.978376 | 4.044233 | 4.190561 | 0.002970 | 0.003896 | 0.003210 |
| parser.test | RUN | 0.928368 | 3.484028 | 3.862528 | 0.002476 | 0.002540 | 0.002396 |
| pilfer.test | RUN | 0.503233 | 1.524354 | 1.896239 | 0.002061 | 0.002238 | 0.002050 |
| pointer.test | RUN | 1.094895 | 4.676147 | 4.352117 | 0.002434 | 0.002558 | 0.002186 |
| result_for.test | RUN | 0.927762 | 2.836006 | 3.784791 | 0.001931 | 0.002079 | 0.001966 |
| serialize.test | RUN | 0.911344 | 2.901314 | 3.356022 | 0.002136 | 0.002366 | 0.002316 |
| serializer.test | RUN | 1.457239 | 8.235304 | 7.852144 | 0.003553 | 0.003652 | 0.003558 |
| snippets.test | RUN | 2.261027 | 10.927420 | 11.633015 | 0.002546 | 0.002550 | 0.002584 |
| static_resource.test | RUN | 0.892715 | 2.540150 | 3.476059 | 0.002266 | 0.002176 | 0.002364 |
| storage_ptr.test | RUN | 0.982592 | 2.745821 | 3.390092 | 0.002097 | 0.001966 | 0.002116 |
| stream_parser.test | RUN | 1.118843 | 4.920019 | 4.331064 | 0.135408 | 0.176441 | 0.101128 |
| string.test | RUN | 1.991500 | 10.781810 | 11.990709 | 0.003478 | 0.002892 | 0.003564 |
| string_view.test | RUN | 0.548842 | 1.693895 | 1.611553 | 0.002094 | 0.002130 | 0.001749 |
| value.test | RUN | 1.845069 | 13.378522 | 10.163411 | 0.004823 | 0.003633 | 0.005718 |
| value_from.test | RUN | 1.830287 | 7.610877 | 7.939518 | 0.002498 | 0.002677 | 0.002109 |
| value_stack.test | RUN | 0.908758 | 2.402147 | 3.451294 | 0.002144 | 0.002430 | 0.002314 |
| value_to.test | RUN | 3.988226 | 24.273442 | 21.231381 | 0.004022 | 0.003607 | 0.004164 |
| value_ref.test | RUN | 1.027247 | 3.339052 | 4.403613 | 0.002314 | 0.002214 | 0.002268 |
| utf8.test | RUN | 0.783230 | 2.339393 | 2.788461 | 0.002202 | 0.002220 | 0.002256 |
| visit.test | RUN | 1.013194 | 3.656990 | 4.110309 | 0.002286 | 0.002098 | 0.002238 |
| d2s_intrinsics_test.test | RUN | 0.733230 | 2.136515 | 2.898728 | 0.002072 | 0.002274 | 0.002058 |
| d2s_table_test.test | RUN | 0.745601 | 2.368537 | 2.960506 | 0.002032 | 0.002167 | 0.002374 |
| d2s_test.test | RUN | 0.789120 | 3.004806 | 3.299478 | 0.002322 | 0.002314 | 0.002352 |
| parse_into.test | RUN | 25.366496 | 191.359874 | 125.797947 | 0.003424 | 0.003307 | 0.003325 |
| limits.test | RUN | 3.052765 | 17.412965 | 14.566025 | 0.002600 | 0.002394 | 0.002346 |
| header_only.test | RUN | 2.078848 | 12.585655 | 10.372625 | 0.002085 | 0.002311 | 0.002082 |
| no_exceptions.test | RUN | 2.892676 | 14.314350 | 14.430737 | 0.002278 | 0.002290 | 0.002232 |
| intrusive_macros.test | RUN | 2.400030 | 14.022046 | 12.145791 | 0.001766 | 0.002417 | 0.002004 |
| _gdb-printers.test | RUN | 0.438970 | 1.123770 | 1.510832 | 0.256344 | 0.385439 | 0.277380 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.919× | 0.904×, 0.934× | 1.014× |
| clang | 1.111× | 1.112×, 1.109× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 9 | 0.002110s | 0.001868s | 0.002066s | native test oracle; output varies |
| basic_parser.test | 1 | 0.419055s | 0.303687s | 0.654491s | native test oracle; output varies |
| conversion.test | 10 | 0.001174s | 0.001134s | 0.001158s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001176s | 0.001144s | 0.001157s | byte equality observed |
| d2s_table_test.test | 10 | 0.001174s | 0.001191s | 0.001188s | byte equality observed |
| d2s_test.test | 10 | 0.001243s | 0.001244s | 0.001245s | byte equality observed |
| doc_background.test | 10 | 0.001182s | 0.001167s | 0.001177s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001220s | 0.001196s | 0.001202s | byte equality observed |
| doc_parsing.test | 10 | 0.001225s | 0.001233s | 0.001224s | byte equality observed |
| doc_quick_look.test | 10 | 0.001197s | 0.001191s | 0.001205s | byte equality observed |
| doc_serializing.test | 10 | 0.001189s | 0.001176s | 0.001174s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001179s | 0.001189s | 0.001201s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001184s | 0.001154s | 0.001172s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001202s | 0.001167s | 0.001208s | byte equality observed |
| double.test | 1 | 1.214538s | 1.193932s | 1.185413s | native test oracle; output varies |
| error.test | 10 | 0.001298s | 0.001306s | 0.001280s | byte equality observed |
| fwd.test | 10 | 0.001178s | 0.001191s | 0.001162s | byte equality observed |
| header_only.test | 10 | 0.001164s | 0.001153s | 0.001149s | byte equality observed |
| intrusive_macros.test | 10 | 0.001215s | 0.001211s | 0.001209s | byte equality observed |
| json.test | 10 | 0.001208s | 0.001191s | 0.001180s | byte equality observed |
| kind.test | 10 | 0.001223s | 0.001228s | 0.001236s | byte equality observed |
| limits.test | 10 | 0.001434s | 0.001429s | 0.001438s | byte equality observed |
| memory_resource.test | 10 | 0.001238s | 0.001229s | 0.001242s | byte equality observed |
| monotonic_resource.test | 10 | 0.001831s | 0.001577s | 0.001695s | native test oracle; output varies |
| natvis.test | 10 | 0.001222s | 0.001235s | 0.001228s | byte equality observed |
| no_exceptions.test | 10 | 0.001217s | 0.001196s | 0.001211s | byte equality observed |
| null_resource.test | 10 | 0.001241s | 0.001238s | 0.001252s | byte equality observed |
| object.test | 4 | 0.005015s | 0.004071s | 0.005037s | native test oracle; output varies |
| parse.test | 10 | 0.001733s | 0.001717s | 0.001756s | byte equality observed |
| parse_into.test | 6 | 0.002745s | 0.002766s | 0.002583s | native test oracle; output varies |
| parser.test | 10 | 0.001348s | 0.001344s | 0.001336s | byte equality observed |
| pilfer.test | 10 | 0.001183s | 0.001168s | 0.001175s | byte equality observed |
| pointer.test | 10 | 0.001416s | 0.001378s | 0.001407s | byte equality observed |
| result_for.test | 10 | 0.001186s | 0.001192s | 0.001232s | byte equality observed |
| serialize.test | 10 | 0.001243s | 0.001264s | 0.001249s | byte equality observed |
| serializer.test | 9 | 0.002033s | 0.002005s | 0.002012s | native test oracle; output varies |
| snippets.test | 10 | 0.001436s | 0.001397s | 0.001432s | byte equality observed |
| static_resource.test | 10 | 0.001272s | 0.001266s | 0.001290s | byte equality observed |
| storage_ptr.test | 10 | 0.001242s | 0.001265s | 0.001286s | byte equality observed |
| stream_parser.test | 1 | 0.080516s | 0.078210s | 0.057095s | native test oracle; output varies |
| string.test | 8 | 0.002098s | 0.001905s | 0.002078s | byte equality observed |
| string_view.test | 10 | 0.001184s | 0.001184s | 0.001207s | byte equality observed |
| utf8.test | 10 | 0.001179s | 0.001184s | 0.001189s | byte equality observed |
| value.test | 6 | 0.002659s | 0.002399s | 0.003013s | native test oracle; output varies |
| value_from.test | 10 | 0.001410s | 0.001379s | 0.001402s | byte equality observed |
| value_ref.test | 10 | 0.001248s | 0.001227s | 0.001260s | byte equality observed |
| value_stack.test | 10 | 0.001261s | 0.001211s | 0.001230s | byte equality observed |
| value_to.test | 6 | 0.002194s | 0.002177s | 0.002202s | native test oracle; output varies |
| visit.test | 10 | 0.001218s | 0.001246s | 0.001257s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
