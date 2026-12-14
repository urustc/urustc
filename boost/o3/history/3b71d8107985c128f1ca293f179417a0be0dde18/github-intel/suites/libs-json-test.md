# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.770152 | 4.235592 | 3.697834 | 0.001926 | 0.001958 | 0.002082 |
| basic_parser.test | RUN | 4.711135 | 100.245960 | 62.457635 | 0.414766 | 0.184673 | 0.568301 |
| conversion.test | RUN | 0.524057 | 1.564638 | 1.834891 | 0.001268 | 0.001171 | 0.001224 |
| doc_background.test | RUN | 0.525511 | 1.514062 | 1.824951 | 0.001143 | 0.001254 | 0.001117 |
| doc_forward_conversion.test | RUN | 0.547343 | 1.811631 | 2.034167 | 0.001364 | 0.001248 | 0.001188 |
| doc_parsing.test | RUN | 0.569308 | 1.689425 | 1.849512 | 0.001201 | 0.001198 | 0.001285 |
| doc_quick_look.test | RUN | 0.734443 | 2.044867 | 2.517870 | 0.001234 | 0.001182 | 0.001335 |
| doc_serializing.test | RUN | 0.491180 | 1.499996 | 1.700392 | 0.001281 | 0.001106 | 0.001286 |
| doc_storage_ptr.test | RUN | 0.505103 | 1.539422 | 1.745475 | 0.001254 | 0.001129 | 0.001417 |
| doc_uses_allocator.test | RUN | 0.501764 | 1.509474 | 1.722113 | 0.001206 | 0.001342 | 0.001255 |
| doc_using_numbers.test | RUN | 0.555906 | 1.575489 | 1.845868 | 0.001334 | 0.001309 | 0.001350 |
| double.test | RUN | 0.609812 | 2.753185 | 2.289200 | 1.233160 | 1.151753 | 1.278143 |
| error.test | RUN | 0.411826 | 1.520034 | 1.419181 | 0.001526 | 0.001390 | 0.001288 |
| fwd.test | RUN | 0.478512 | 1.550098 | 1.857022 | 0.001216 | 0.001344 | 0.001352 |
| json.test | RUN | 0.497524 | 1.798599 | 1.996588 | 0.001339 | 0.001355 | 0.001447 |
| kind.test | RUN | 0.362202 | 1.373578 | 1.383910 | 0.001334 | 0.001234 | 0.001442 |
| memory_resource.test | RUN | 0.505991 | 1.820843 | 1.940120 | 0.001179 | 0.001123 | 0.001301 |
| monotonic_resource.test | RUN | 0.503851 | 1.722618 | 1.774584 | 0.001861 | 0.001712 | 0.001783 |
| natvis.test | RUN | 0.506376 | 1.584800 | 1.767167 | 0.001305 | 0.001238 | 0.001196 |
| null_resource.test | RUN | 0.411779 | 1.388416 | 1.442963 | 0.001442 | 0.001314 | 0.001258 |
| object.test | RUN | 0.878437 | 5.033493 | 4.419542 | 0.005165 | 0.004035 | 0.004800 |
| parse.test | RUN | 0.550004 | 2.515310 | 2.018033 | 0.001603 | 0.001771 | 0.001796 |
| parser.test | RUN | 0.522236 | 2.113676 | 1.903436 | 0.001290 | 0.001338 | 0.001457 |
| pilfer.test | RUN | 0.279945 | 0.953598 | 0.928282 | 0.001114 | 0.001217 | 0.001119 |
| pointer.test | RUN | 0.632052 | 2.885745 | 2.504551 | 0.001590 | 0.001522 | 0.001377 |
| result_for.test | RUN | 0.522624 | 1.699755 | 1.845305 | 0.001332 | 0.001183 | 0.001257 |
| serialize.test | RUN | 0.530990 | 1.772505 | 1.786575 | 0.001322 | 0.001409 | 0.001419 |
| serializer.test | RUN | 0.868499 | 5.144716 | 4.187615 | 0.002058 | 0.002066 | 0.002130 |
| snippets.test | RUN | 1.373405 | 7.544685 | 6.158308 | 0.001421 | 0.001629 | 0.001640 |
| static_resource.test | RUN | 0.503552 | 1.558184 | 1.722552 | 0.001365 | 0.001319 | 0.001282 |
| storage_ptr.test | RUN | 0.531583 | 1.698314 | 1.834027 | 0.001173 | 0.001361 | 0.001227 |
| stream_parser.test | RUN | 0.644164 | 3.229348 | 2.602201 | 0.070005 | 0.070842 | 0.064918 |
| string.test | RUN | 1.228599 | 8.078633 | 6.514493 | 0.002074 | 0.002012 | 0.002060 |
| string_view.test | RUN | 0.311822 | 1.033597 | 1.061531 | 0.001338 | 0.001316 | 0.001227 |
| value.test | RUN | 1.141435 | 8.223612 | 5.574395 | 0.002688 | 0.002377 | 0.002986 |
| value_from.test | RUN | 1.064502 | 5.291509 | 4.803357 | 0.001343 | 0.001375 | 0.001434 |
| value_stack.test | RUN | 0.496277 | 1.533751 | 1.688902 | 0.001348 | 0.001392 | 0.001218 |
| value_to.test | RUN | 2.489015 | 16.230418 | 12.558203 | 0.002248 | 0.002391 | 0.002353 |
| value_ref.test | RUN | 0.569984 | 2.261463 | 2.123451 | 0.001272 | 0.001276 | 0.001306 |
| utf8.test | RUN | 0.432099 | 1.436165 | 1.441050 | 0.001173 | 0.001235 | 0.001298 |
| visit.test | RUN | 0.571690 | 2.239810 | 2.038455 | 0.001451 | 0.001308 | 0.001186 |
| d2s_intrinsics_test.test | RUN | 0.419200 | 1.425858 | 1.405089 | 0.001284 | 0.001350 | 0.001341 |
| d2s_table_test.test | RUN | 0.429132 | 1.545145 | 1.470504 | 0.001199 | 0.001209 | 0.001314 |
| d2s_test.test | RUN | 0.454116 | 1.856954 | 1.712517 | 0.001312 | 0.001466 | 0.001357 |
| parse_into.test | RUN | 16.450801 | 131.956114 | 82.493615 | 0.002171 | 0.002093 | 0.002224 |
| limits.test | RUN | 1.870750 | 12.279469 | 7.994412 | 0.001614 | 0.001506 | 0.001508 |
| header_only.test | RUN | 1.211309 | 8.863031 | 6.013098 | 0.001213 | 0.001262 | 0.001182 |
| no_exceptions.test | RUN | 1.717075 | 10.017699 | 7.333979 | 0.001218 | 0.001324 | 0.001226 |
| intrusive_macros.test | RUN | 1.459365 | 9.747207 | 6.914051 | 0.001470 | 0.001322 | 0.001289 |
| _gdb-printers.test | RUN | 0.234178 | 0.650149 | 0.797276 | 0.147723 | 0.241587 | 0.171754 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.900× | 0.900×, 0.901× | 0.993× |
| clang | 1.151× | 1.146×, 1.156× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001356s | 0.001200s | 0.001299s | byte equality observed |
| basic_parser.test | 1 | 0.284670s | 0.187809s | 0.430426s | native test oracle; output varies |
| conversion.test | 10 | 0.000736s | 0.000738s | 0.000722s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000734s | 0.000740s | 0.000716s | byte equality observed |
| d2s_table_test.test | 10 | 0.000750s | 0.000748s | 0.000734s | byte equality observed |
| d2s_test.test | 10 | 0.000778s | 0.000777s | 0.000758s | byte equality observed |
| doc_background.test | 10 | 0.000740s | 0.000745s | 0.000714s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000756s | 0.000759s | 0.000745s | byte equality observed |
| doc_parsing.test | 10 | 0.000767s | 0.000768s | 0.000754s | byte equality observed |
| doc_quick_look.test | 10 | 0.000749s | 0.000761s | 0.000729s | byte equality observed |
| doc_serializing.test | 10 | 0.000742s | 0.000749s | 0.000714s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000752s | 0.000769s | 0.000732s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000752s | 0.000743s | 0.000717s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000737s | 0.000753s | 0.000712s | byte equality observed |
| double.test | 1 | 0.825375s | 0.806113s | 0.864883s | native test oracle; output varies |
| error.test | 10 | 0.000786s | 0.000770s | 0.000779s | byte equality observed |
| fwd.test | 10 | 0.000743s | 0.000747s | 0.000736s | byte equality observed |
| header_only.test | 10 | 0.000731s | 0.000730s | 0.000712s | byte equality observed |
| intrusive_macros.test | 10 | 0.000773s | 0.000762s | 0.000753s | byte equality observed |
| json.test | 10 | 0.000758s | 0.000752s | 0.000770s | byte equality observed |
| kind.test | 10 | 0.000779s | 0.000783s | 0.000737s | byte equality observed |
| limits.test | 10 | 0.000913s | 0.000900s | 0.000907s | byte equality observed |
| memory_resource.test | 10 | 0.000771s | 0.000762s | 0.000769s | byte equality observed |
| monotonic_resource.test | 10 | 0.001138s | 0.001136s | 0.001122s | byte equality observed |
| natvis.test | 10 | 0.000783s | 0.000764s | 0.000763s | byte equality observed |
| no_exceptions.test | 10 | 0.000772s | 0.000770s | 0.000752s | byte equality observed |
| null_resource.test | 10 | 0.000785s | 0.000797s | 0.000780s | byte equality observed |
| object.test | 6 | 0.003337s | 0.002798s | 0.003275s | native test oracle; output varies |
| parse.test | 10 | 0.001086s | 0.001086s | 0.001067s | byte equality observed |
| parse_into.test | 8 | 0.001862s | 0.001764s | 0.001711s | native test oracle; output varies |
| parser.test | 10 | 0.000876s | 0.000855s | 0.000862s | byte equality observed |
| pilfer.test | 10 | 0.000744s | 0.000731s | 0.000734s | byte equality observed |
| pointer.test | 10 | 0.000905s | 0.000892s | 0.000900s | byte equality observed |
| result_for.test | 10 | 0.000760s | 0.000752s | 0.000749s | byte equality observed |
| serialize.test | 10 | 0.000782s | 0.000762s | 0.000787s | byte equality observed |
| serializer.test | 10 | 0.001338s | 0.001350s | 0.001327s | byte equality observed |
| snippets.test | 10 | 0.000906s | 0.000884s | 0.000880s | byte equality observed |
| static_resource.test | 10 | 0.000812s | 0.000802s | 0.000798s | byte equality observed |
| storage_ptr.test | 10 | 0.000795s | 0.000787s | 0.000784s | byte equality observed |
| stream_parser.test | 1 | 0.042568s | 0.040317s | 0.042699s | native test oracle; output varies |
| string.test | 10 | 0.001329s | 0.001135s | 0.001311s | byte equality observed |
| string_view.test | 10 | 0.000752s | 0.000752s | 0.000743s | byte equality observed |
| utf8.test | 10 | 0.000740s | 0.000749s | 0.000743s | byte equality observed |
| value.test | 10 | 0.001683s | 0.001577s | 0.001961s | native test oracle; output varies |
| value_from.test | 10 | 0.000892s | 0.000875s | 0.000886s | byte equality observed |
| value_ref.test | 10 | 0.000804s | 0.000786s | 0.000786s | byte equality observed |
| value_stack.test | 10 | 0.000782s | 0.000782s | 0.000765s | byte equality observed |
| value_to.test | 10 | 0.001420s | 0.001416s | 0.001408s | byte equality observed |
| visit.test | 10 | 0.000783s | 0.000784s | 0.000749s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
