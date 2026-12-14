# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.780584 | 4.379526 | 3.695924 | 0.002204 | 0.002066 | 0.002259 |
| basic_parser.test | RUN | 4.844819 | 110.745458 | 64.105317 | 0.406850 | 0.180897 | 0.425889 |
| conversion.test | RUN | 0.543426 | 1.643319 | 1.813947 | 0.001497 | 0.001165 | 0.001283 |
| doc_background.test | RUN | 0.546715 | 1.557345 | 1.791665 | 0.001274 | 0.001268 | 0.001207 |
| doc_forward_conversion.test | RUN | 0.563282 | 1.874613 | 2.040797 | 0.001309 | 0.001244 | 0.001378 |
| doc_parsing.test | RUN | 0.601980 | 1.720207 | 1.882961 | 0.001389 | 0.001360 | 0.001290 |
| doc_quick_look.test | RUN | 0.762761 | 2.115806 | 2.521912 | 0.001354 | 0.001102 | 0.001297 |
| doc_serializing.test | RUN | 0.502817 | 1.546432 | 1.727626 | 0.001237 | 0.001133 | 0.001265 |
| doc_storage_ptr.test | RUN | 0.515075 | 1.567695 | 1.773088 | 0.001336 | 0.001412 | 0.001312 |
| doc_uses_allocator.test | RUN | 0.533947 | 1.555443 | 1.735879 | 0.001403 | 0.001155 | 0.001309 |
| doc_using_numbers.test | RUN | 0.590085 | 1.587927 | 1.887699 | 0.001376 | 0.001406 | 0.001329 |
| double.test | RUN | 0.606417 | 2.753304 | 2.320370 | 1.244381 | 1.211618 | 1.302965 |
| error.test | RUN | 0.438639 | 1.558929 | 1.310905 | 0.001315 | 0.001435 | 0.001157 |
| fwd.test | RUN | 0.493960 | 1.540756 | 1.741012 | 0.001292 | 0.001400 | 0.001298 |
| json.test | RUN | 0.513880 | 1.734468 | 2.011690 | 0.001567 | 0.001252 | 0.001336 |
| kind.test | RUN | 0.376455 | 1.432640 | 1.428794 | 0.001251 | 0.001353 | 0.001292 |
| memory_resource.test | RUN | 0.530488 | 1.828047 | 1.916760 | 0.001282 | 0.001415 | 0.001407 |
| monotonic_resource.test | RUN | 0.514020 | 1.771797 | 1.809305 | 0.001912 | 0.002020 | 0.001824 |
| natvis.test | RUN | 0.524754 | 1.687572 | 1.786052 | 0.001368 | 0.001347 | 0.001306 |
| null_resource.test | RUN | 0.430495 | 1.417475 | 1.418830 | 0.001311 | 0.001416 | 0.001372 |
| object.test | RUN | 0.917544 | 5.124018 | 4.450572 | 0.005255 | 0.004575 | 0.005211 |
| parse.test | RUN | 0.576926 | 2.568726 | 2.049210 | 0.001774 | 0.001852 | 0.001821 |
| parser.test | RUN | 0.541987 | 2.196832 | 1.929569 | 0.001419 | 0.001412 | 0.001399 |
| pilfer.test | RUN | 0.293422 | 0.987456 | 0.916978 | 0.001183 | 0.001202 | 0.001228 |
| pointer.test | RUN | 0.641593 | 2.928955 | 2.497786 | 0.001501 | 0.001654 | 0.001777 |
| result_for.test | RUN | 0.525126 | 1.762514 | 1.912126 | 0.001188 | 0.001400 | 0.001309 |
| serialize.test | RUN | 0.530167 | 1.816113 | 1.819614 | 0.001322 | 0.001453 | 0.001622 |
| serializer.test | RUN | 0.872781 | 5.270301 | 4.315602 | 0.002174 | 0.002270 | 0.002106 |
| snippets.test | RUN | 1.388613 | 7.565205 | 6.073982 | 0.001822 | 0.001682 | 0.001612 |
| static_resource.test | RUN | 0.516452 | 1.601252 | 1.813540 | 0.001260 | 0.001609 | 0.001417 |
| storage_ptr.test | RUN | 0.540156 | 1.780624 | 1.872571 | 0.001290 | 0.001414 | 0.001392 |
| stream_parser.test | RUN | 0.656790 | 3.320149 | 2.748600 | 0.071091 | 0.069962 | 0.068934 |
| string.test | RUN | 1.238680 | 8.545698 | 6.802084 | 0.002119 | 0.002227 | 0.002244 |
| string_view.test | RUN | 0.313975 | 1.054254 | 1.020436 | 0.001214 | 0.001397 | 0.001487 |
| value.test | RUN | 1.175590 | 9.066786 | 5.650902 | 0.002806 | 0.002735 | 0.003106 |
| value_from.test | RUN | 1.097356 | 5.369743 | 4.791325 | 0.001379 | 0.001747 | 0.001465 |
| value_stack.test | RUN | 0.508273 | 1.619602 | 1.709149 | 0.001345 | 0.001589 | 0.001363 |
| value_to.test | RUN | 2.555936 | 16.996769 | 12.942124 | 0.002362 | 0.002568 | 0.002487 |
| value_ref.test | RUN | 0.578287 | 2.310378 | 2.188295 | 0.001467 | 0.001465 | 0.001499 |
| utf8.test | RUN | 0.435052 | 1.502058 | 1.452115 | 0.001360 | 0.001374 | 0.001248 |
| visit.test | RUN | 0.580304 | 2.426895 | 2.053679 | 0.001244 | 0.001533 | 0.001314 |
| d2s_intrinsics_test.test | RUN | 0.426761 | 1.419576 | 1.424301 | 0.001315 | 0.001156 | 0.001328 |
| d2s_table_test.test | RUN | 0.435778 | 1.553599 | 1.488336 | 0.001345 | 0.001568 | 0.001352 |
| d2s_test.test | RUN | 0.465491 | 1.864738 | 1.735857 | 0.001434 | 0.001426 | 0.001441 |
| parse_into.test | RUN | 16.666658 | 138.405941 | 83.407716 | 0.002424 | 0.002388 | 0.002381 |
| limits.test | RUN | 1.862440 | 12.201862 | 8.556980 | 0.001611 | 0.001940 | 0.001766 |
| header_only.test | RUN | 1.281373 | 9.161893 | 6.202948 | 0.001327 | 0.001560 | 0.001269 |
| no_exceptions.test | RUN | 1.769616 | 10.494179 | 7.950550 | 0.001380 | 0.001456 | 0.001244 |
| intrusive_macros.test | RUN | 1.479482 | 9.934236 | 7.003695 | 0.001231 | 0.001499 | 0.001293 |
| _gdb-printers.test | RUN | 0.237857 | 0.685397 | 0.818763 | 0.149746 | 0.225818 | 0.183991 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.899× | 0.896×, 0.902× | 0.988× |
| clang | 1.154× | 1.149×, 1.159× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001393s | 0.001225s | 0.001346s | byte equality observed |
| basic_parser.test | 1 | 0.286446s | 0.188535s | 0.434633s | native test oracle; output varies |
| conversion.test | 10 | 0.000749s | 0.000767s | 0.000739s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000752s | 0.000741s | 0.000734s | byte equality observed |
| d2s_table_test.test | 10 | 0.000776s | 0.000785s | 0.000759s | byte equality observed |
| d2s_test.test | 10 | 0.000803s | 0.000778s | 0.000780s | byte equality observed |
| doc_background.test | 10 | 0.000775s | 0.000737s | 0.000734s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000793s | 0.000792s | 0.000787s | byte equality observed |
| doc_parsing.test | 10 | 0.000807s | 0.000790s | 0.000771s | byte equality observed |
| doc_quick_look.test | 10 | 0.000784s | 0.000790s | 0.000757s | byte equality observed |
| doc_serializing.test | 10 | 0.000775s | 0.000758s | 0.000736s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000784s | 0.000776s | 0.000757s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000784s | 0.000769s | 0.000732s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000788s | 0.000773s | 0.000747s | byte equality observed |
| double.test | 1 | 0.830653s | 0.806053s | 0.871733s | native test oracle; output varies |
| error.test | 10 | 0.000889s | 0.000845s | 0.000886s | byte equality observed |
| fwd.test | 10 | 0.000779s | 0.000770s | 0.000786s | byte equality observed |
| header_only.test | 10 | 0.000753s | 0.000744s | 0.000753s | byte equality observed |
| intrusive_macros.test | 10 | 0.000806s | 0.000803s | 0.000798s | byte equality observed |
| json.test | 10 | 0.000785s | 0.000761s | 0.000804s | byte equality observed |
| kind.test | 10 | 0.000803s | 0.000787s | 0.000800s | byte equality observed |
| limits.test | 10 | 0.000945s | 0.000907s | 0.000926s | byte equality observed |
| memory_resource.test | 10 | 0.000796s | 0.000782s | 0.000780s | byte equality observed |
| monotonic_resource.test | 10 | 0.001186s | 0.001149s | 0.001152s | byte equality observed |
| natvis.test | 10 | 0.000812s | 0.000792s | 0.000797s | byte equality observed |
| no_exceptions.test | 10 | 0.000789s | 0.000780s | 0.000768s | byte equality observed |
| null_resource.test | 10 | 0.000810s | 0.000811s | 0.000799s | byte equality observed |
| object.test | 6 | 0.003395s | 0.002839s | 0.003321s | native test oracle; output varies |
| parse.test | 10 | 0.001123s | 0.001107s | 0.001115s | byte equality observed |
| parse_into.test | 9 | 0.001849s | 0.001789s | 0.001771s | native test oracle; output varies |
| parser.test | 10 | 0.000884s | 0.000869s | 0.000873s | byte equality observed |
| pilfer.test | 10 | 0.000773s | 0.000763s | 0.000757s | byte equality observed |
| pointer.test | 10 | 0.000934s | 0.000915s | 0.000910s | byte equality observed |
| result_for.test | 10 | 0.000766s | 0.000766s | 0.000766s | byte equality observed |
| serialize.test | 10 | 0.000801s | 0.000806s | 0.000797s | byte equality observed |
| serializer.test | 10 | 0.001383s | 0.001370s | 0.001362s | byte equality observed |
| snippets.test | 10 | 0.000940s | 0.000934s | 0.000917s | byte equality observed |
| static_resource.test | 10 | 0.000832s | 0.000833s | 0.000813s | byte equality observed |
| storage_ptr.test | 10 | 0.000805s | 0.000799s | 0.000778s | byte equality observed |
| stream_parser.test | 1 | 0.043249s | 0.040347s | 0.043612s | native test oracle; output varies |
| string.test | 10 | 0.001407s | 0.001197s | 0.001406s | byte equality observed |
| string_view.test | 10 | 0.000773s | 0.000758s | 0.000769s | byte equality observed |
| utf8.test | 10 | 0.000774s | 0.000767s | 0.000770s | byte equality observed |
| value.test | 9 | 0.001733s | 0.001597s | 0.002008s | native test oracle; output varies |
| value_from.test | 10 | 0.000914s | 0.000921s | 0.000903s | byte equality observed |
| value_ref.test | 10 | 0.000816s | 0.000812s | 0.000807s | byte equality observed |
| value_stack.test | 10 | 0.000810s | 0.000798s | 0.000786s | byte equality observed |
| value_to.test | 10 | 0.001465s | 0.001440s | 0.001458s | native test oracle; output varies |
| visit.test | 10 | 0.000791s | 0.000785s | 0.000801s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
