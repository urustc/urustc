# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.300388 | 6.619211 | 6.865473 | 0.003307 | 0.002827 | 0.003657 |
| basic_parser.test | RUN | 7.310771 | 150.459299 | 101.947685 | 0.712419 | 0.275931 | 1.077006 |
| conversion.test | RUN | 0.884225 | 2.492885 | 3.681112 | 0.001790 | 0.001867 | 0.002145 |
| doc_background.test | RUN | 0.926736 | 2.560278 | 3.626648 | 0.002110 | 0.002036 | 0.002089 |
| doc_forward_conversion.test | RUN | 0.932934 | 2.978983 | 4.014844 | 0.001932 | 0.002220 | 0.002208 |
| doc_parsing.test | RUN | 0.973877 | 2.795911 | 3.549273 | 0.002151 | 0.001920 | 0.001864 |
| doc_quick_look.test | RUN | 1.233985 | 3.324821 | 4.980926 | 0.001866 | 0.002206 | 0.001966 |
| doc_serializing.test | RUN | 0.869073 | 2.422895 | 3.441296 | 0.001908 | 0.001995 | 0.001654 |
| doc_storage_ptr.test | RUN | 0.863209 | 2.362844 | 3.501832 | 0.002151 | 0.002167 | 0.001988 |
| doc_uses_allocator.test | RUN | 0.868194 | 2.432006 | 3.435837 | 0.002163 | 0.002240 | 0.002124 |
| doc_using_numbers.test | RUN | 0.967579 | 2.442879 | 3.809456 | 0.001838 | 0.002221 | 0.002164 |
| double.test | RUN | 0.988920 | 4.201508 | 4.452662 | 1.916116 | 1.801106 | 2.193628 |
| error.test | RUN | 0.713379 | 2.270178 | 2.971327 | 0.002114 | 0.002192 | 0.001957 |
| fwd.test | RUN | 0.858501 | 2.501862 | 3.103609 | 0.001986 | 0.002145 | 0.001923 |
| json.test | RUN | 0.948365 | 2.904495 | 3.937803 | 0.001946 | 0.002015 | 0.002120 |
| kind.test | RUN | 0.708316 | 2.102524 | 2.702621 | 0.001940 | 0.002024 | 0.002038 |
| memory_resource.test | RUN | 0.936402 | 2.907558 | 3.827516 | 0.002130 | 0.002346 | 0.002182 |
| monotonic_resource.test | RUN | 0.889521 | 2.697835 | 3.300612 | 0.003201 | 0.002784 | 0.003072 |
| natvis.test | RUN | 0.887629 | 2.532275 | 3.351043 | 0.002148 | 0.002381 | 0.002042 |
| null_resource.test | RUN | 0.706408 | 2.208593 | 2.777298 | 0.002234 | 0.002048 | 0.002203 |
| object.test | RUN | 1.500461 | 7.773174 | 7.718427 | 0.008755 | 0.008032 | 0.009562 |
| parse.test | RUN | 0.960547 | 3.871835 | 4.135453 | 0.002766 | 0.003065 | 0.002710 |
| parser.test | RUN | 0.927477 | 3.336673 | 3.493824 | 0.002370 | 0.002239 | 0.002034 |
| pilfer.test | RUN | 0.480356 | 1.469332 | 1.834063 | 0.002067 | 0.002212 | 0.002074 |
| pointer.test | RUN | 1.085753 | 4.584447 | 4.330484 | 0.002044 | 0.002323 | 0.002210 |
| result_for.test | RUN | 0.898770 | 2.779959 | 3.711906 | 0.001822 | 0.002202 | 0.002028 |
| serialize.test | RUN | 0.919845 | 2.855197 | 3.283071 | 0.002184 | 0.002330 | 0.002258 |
| serializer.test | RUN | 1.429580 | 8.106056 | 7.806730 | 0.003504 | 0.003619 | 0.003529 |
| snippets.test | RUN | 2.281741 | 10.727203 | 10.283086 | 0.002100 | 0.002284 | 0.002197 |
| static_resource.test | RUN | 0.915948 | 2.432136 | 3.356337 | 0.002142 | 0.002078 | 0.002217 |
| storage_ptr.test | RUN | 0.909259 | 2.603518 | 3.703468 | 0.002284 | 0.002149 | 0.002298 |
| stream_parser.test | RUN | 1.086211 | 4.576120 | 5.271913 | 0.130259 | 0.170428 | 0.130050 |
| string.test | RUN | 1.964784 | 11.897733 | 10.444324 | 0.002679 | 0.003130 | 0.003552 |
| string_view.test | RUN | 0.547734 | 1.660759 | 2.028841 | 0.001956 | 0.001788 | 0.002084 |
| value.test | RUN | 1.797681 | 11.787189 | 10.325339 | 0.004570 | 0.004508 | 0.004430 |
| value_from.test | RUN | 1.752622 | 7.823925 | 8.651829 | 0.002320 | 0.002080 | 0.002253 |
| value_stack.test | RUN | 0.846128 | 2.487631 | 3.291767 | 0.001953 | 0.002318 | 0.001934 |
| value_to.test | RUN | 3.967661 | 23.455065 | 20.977885 | 0.003963 | 0.004216 | 0.004008 |
| value_ref.test | RUN | 1.041133 | 3.500313 | 4.074931 | 0.001902 | 0.002182 | 0.002182 |
| utf8.test | RUN | 0.747987 | 2.122512 | 2.921827 | 0.002166 | 0.001919 | 0.002086 |
| visit.test | RUN | 1.019376 | 3.573104 | 3.821514 | 0.001884 | 0.002154 | 0.002104 |
| d2s_intrinsics_test.test | RUN | 0.741475 | 2.024629 | 2.802993 | 0.002174 | 0.002060 | 0.002006 |
| d2s_table_test.test | RUN | 0.737828 | 2.232812 | 2.623064 | 0.002030 | 0.001851 | 0.002190 |
| d2s_test.test | RUN | 0.765517 | 2.706834 | 3.061403 | 0.002270 | 0.002012 | 0.002198 |
| parse_into.test | RUN | 24.805486 | 186.235406 | 123.857152 | 0.003704 | 0.003392 | 0.003046 |
| limits.test | RUN | 3.014287 | 17.061217 | 13.773441 | 0.002373 | 0.002254 | 0.002084 |
| header_only.test | RUN | 2.062320 | 12.266737 | 10.386786 | 0.002026 | 0.002154 | 0.002093 |
| no_exceptions.test | RUN | 2.841894 | 15.151734 | 12.680314 | 0.002160 | 0.002074 | 0.002118 |
| intrusive_macros.test | RUN | 2.404800 | 13.954719 | 12.209575 | 0.001612 | 0.002031 | 0.002119 |
| _gdb-printers.test | RUN | 0.403317 | 0.990350 | 1.667099 | 0.240930 | 0.373952 | 0.266831 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.898× | 0.910×, 0.887× | 0.999× |
| clang | 1.108× | 1.118×, 1.099× | 0.977× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 8 | 0.002064s | 0.001845s | 0.002009s | native test oracle; output varies |
| basic_parser.test | 1 | 0.420292s | 0.301563s | 0.648514s | native test oracle; output varies |
| conversion.test | 10 | 0.001143s | 0.001119s | 0.001116s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001140s | 0.001131s | 0.001144s | byte equality observed |
| d2s_table_test.test | 10 | 0.001159s | 0.001152s | 0.001181s | byte equality observed |
| d2s_test.test | 10 | 0.001222s | 0.001213s | 0.001199s | byte equality observed |
| doc_background.test | 10 | 0.001153s | 0.001121s | 0.001133s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001186s | 0.001184s | 0.001180s | byte equality observed |
| doc_parsing.test | 10 | 0.001201s | 0.001193s | 0.001174s | byte equality observed |
| doc_quick_look.test | 10 | 0.001176s | 0.001167s | 0.001178s | byte equality observed |
| doc_serializing.test | 10 | 0.001166s | 0.001146s | 0.001128s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001169s | 0.001178s | 0.001149s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001187s | 0.001145s | 0.001150s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001181s | 0.001146s | 0.001147s | byte equality observed |
| double.test | 1 | 1.210194s | 1.158403s | 1.169571s | native test oracle; output varies |
| error.test | 10 | 0.001245s | 0.001261s | 0.001220s | byte equality observed |
| fwd.test | 10 | 0.001182s | 0.001147s | 0.001171s | byte equality observed |
| header_only.test | 10 | 0.001157s | 0.001140s | 0.001136s | byte equality observed |
| intrusive_macros.test | 10 | 0.001216s | 0.001191s | 0.001197s | byte equality observed |
| json.test | 10 | 0.001177s | 0.001172s | 0.001183s | byte equality observed |
| kind.test | 10 | 0.001198s | 0.001194s | 0.001180s | byte equality observed |
| limits.test | 10 | 0.001390s | 0.001361s | 0.001346s | byte equality observed |
| memory_resource.test | 10 | 0.001188s | 0.001207s | 0.001161s | byte equality observed |
| monotonic_resource.test | 10 | 0.001771s | 0.001556s | 0.001649s | byte equality observed |
| natvis.test | 10 | 0.001203s | 0.001204s | 0.001186s | byte equality observed |
| no_exceptions.test | 10 | 0.001202s | 0.001208s | 0.001176s | byte equality observed |
| null_resource.test | 10 | 0.001227s | 0.001230s | 0.001200s | byte equality observed |
| object.test | 4 | 0.004933s | 0.004033s | 0.004838s | native test oracle; output varies |
| parse.test | 10 | 0.001742s | 0.001632s | 0.001632s | byte equality observed |
| parse_into.test | 6 | 0.002793s | 0.002530s | 0.002413s | native test oracle; output varies |
| parser.test | 10 | 0.001327s | 0.001314s | 0.001287s | byte equality observed |
| pilfer.test | 10 | 0.001161s | 0.001149s | 0.001138s | byte equality observed |
| pointer.test | 10 | 0.001395s | 0.001364s | 0.001360s | byte equality observed |
| result_for.test | 10 | 0.001174s | 0.001159s | 0.001147s | byte equality observed |
| serialize.test | 10 | 0.001212s | 0.001230s | 0.001202s | byte equality observed |
| serializer.test | 9 | 0.002013s | 0.001977s | 0.001941s | native test oracle; output varies |
| snippets.test | 10 | 0.001391s | 0.001391s | 0.001388s | byte equality observed |
| static_resource.test | 10 | 0.001253s | 0.001261s | 0.001203s | byte equality observed |
| storage_ptr.test | 10 | 0.001225s | 0.001227s | 0.001205s | byte equality observed |
| stream_parser.test | 1 | 0.080810s | 0.078699s | 0.056910s | native test oracle; output varies |
| string.test | 8 | 0.001997s | 0.001718s | 0.001936s | byte equality observed |
| string_view.test | 10 | 0.001160s | 0.001146s | 0.001153s | byte equality observed |
| utf8.test | 10 | 0.001168s | 0.001154s | 0.001166s | byte equality observed |
| value.test | 7 | 0.002626s | 0.002342s | 0.003054s | native test oracle; output varies |
| value_from.test | 10 | 0.001375s | 0.001353s | 0.001361s | byte equality observed |
| value_ref.test | 10 | 0.001239s | 0.001222s | 0.001204s | byte equality observed |
| value_stack.test | 10 | 0.001211s | 0.001191s | 0.001212s | byte equality observed |
| value_to.test | 8 | 0.002111s | 0.002093s | 0.002112s | native test oracle; output varies |
| visit.test | 10 | 0.001206s | 0.001188s | 0.001192s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
