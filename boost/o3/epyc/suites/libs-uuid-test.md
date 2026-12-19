# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.330597 | 0.704475 | 1.031793 | 0.000565 | 0.000664 | 0.001580 |
| test_uuid.test | RUN | 0.196474 | 0.573694 | 0.683486 | 0.001540 | 0.001637 | 0.001474 |
| test_uuid_no_simd.test | RUN | 0.200481 | 0.579516 | 0.625328 | 0.001448 | 0.001604 | 0.001474 |
| test_uuid_2.test | RUN | 0.138274 | 0.417552 | 0.450682 | 0.001599 | 0.001497 | 0.001245 |
| test_uuid_3.test | RUN | 0.115702 | 0.330490 | 0.360176 | 0.001384 | 0.001658 | 0.001275 |
| test_alignment.test | RUN | 0.108862 | 0.284847 | 0.324461 | 0.001467 | 0.001595 | 0.001475 |
| test_alignment_2.test | RUN | 0.109633 | 0.265427 | 0.324172 | 0.001576 | 0.001539 | 0.001433 |
| test_attribute_packed.test | RUN | 0.111233 | 0.273848 | 0.316127 | 0.001423 | 0.001389 | 0.001225 |
| test_pragma_pack.test | RUN | 0.109354 | 0.272818 | 0.333741 | 0.001360 | 0.001381 | 0.001328 |
| test_data.test | RUN | 0.125330 | 0.386653 | 0.459871 | 0.001366 | 0.001395 | 0.001471 |
| test_comparison.test | RUN | 0.185233 | 0.389342 | 0.644027 | 0.001675 | 0.001384 | 0.001399 |
| test_comparison_no_simd.test | RUN | 0.175953 | 0.639072 | 0.584069 | 0.001166 | 0.001706 | 0.001464 |
| test_io.test | RUN | 0.206975 | 1.086780 | 0.951829 | 0.001683 | 0.001660 | 0.001604 |
| test_io_no_simd.test | RUN | 0.215505 | 1.083834 | 0.917419 | 0.001457 | 0.001645 | 0.001557 |
| test_io_2.test | RUN | 0.174777 | 1.126126 | 0.682211 | 0.001375 | 0.001726 | 0.001541 |
| test_io_2_no_simd.test | RUN | 0.158565 | 1.058029 | 0.638873 | 0.001714 | 0.001720 | 0.001564 |
| test_to_chars.test | RUN | 0.162751 | 0.718615 | 0.635929 | 0.001636 | 0.001612 | 0.001517 |
| test_to_chars_no_simd.test | RUN | 0.154925 | 0.718999 | 0.621165 | 0.001562 | 0.001677 | 0.001514 |
| test_to_chars_2.test | RUN | 0.189614 | 1.292659 | 0.753675 | 0.001471 | 0.001634 | 0.001336 |
| test_to_chars_2_no_simd.test | RUN | 0.193535 | 1.390364 | 0.696565 | 0.001337 | 0.001654 | 0.001526 |
| test_to_chars_3.test | RUN | 0.141600 | 0.460283 | 0.461403 | 0.001469 | 0.001687 | 0.001512 |
| test_from_chars.test | RUN | 0.142495 | 0.671769 | 0.521055 | 0.001442 | 0.001612 | 0.001416 |
| test_from_chars_no_simd.test | RUN | 0.120687 | 0.532559 | 0.437480 | 0.001401 | 0.001636 | 0.001314 |
| test_from_chars_2.test | RUN | 0.138576 | 0.626985 | 0.506179 | 0.001379 | 0.001316 | 0.001512 |
| test_from_chars_2_no_simd.test | RUN | 0.120844 | 0.471916 | 0.423057 | 0.001592 | 0.001688 | 0.001321 |
| test_uuid_from_string.test | RUN | 0.171899 | 0.597395 | 0.623207 | 0.001369 | 0.001640 | 0.001296 |
| test_uuid_from_string_2.test | RUN | 0.153068 | 0.517300 | 0.511149 | 0.001544 | 0.001508 | 0.001714 |
| test_uuid_from_string_3.test | RUN | 0.153770 | 0.633860 | 0.544157 | 0.001471 | 0.001546 | 0.001540 |
| test_uuid_clock.test | RUN | 0.099549 | 0.258528 | 0.316544 | 0.001289 | 0.001720 | 0.001277 |
| test_nil_generator.test | RUN | 0.116595 | 0.293559 | 0.367247 | 0.001569 | 0.001593 | 0.001516 |
| test_string_generator.test | RUN | 0.147029 | 0.502089 | 0.521013 | 0.001563 | 0.001526 | 0.001418 |
| test_string_generator_2.test | RUN | 0.179654 | 0.709291 | 0.569698 | 0.001408 | 0.001556 | 0.001367 |
| test_random_generator.test | RUN | 0.251439 | 1.365088 | 0.838481 | 0.058879 | 0.059463 | 0.056576 |
| test_random_generator_2.test | RUN | 0.176556 | 0.527630 | 0.591928 | 0.001397 | 0.001686 | 0.001359 |
| test_name_generator.test | RUN | 0.157347 | 1.717116 | 0.628263 | 0.001112 | 0.001674 | 0.001520 |
| test_namespaces.test | RUN | 0.125785 | 0.387280 | 0.311161 | 0.001258 | 0.001613 | 0.001449 |
| test_name_generator_md5.test | RUN | 0.162895 | 0.853637 | 0.625599 | 0.001468 | 0.001701 | 0.001662 |
| test_name_generator_sha1.test | RUN | 0.158842 | 2.502864 | 0.606071 | 0.001360 | 0.001738 | 0.001415 |
| test_time_generator.test | RUN | 0.175640 | 0.532734 | 0.587422 | 0.001309 | 0.001695 | 0.001364 |
| test_time_generator_v1.test | RUN | 0.190623 | 0.598878 | 0.650526 | 0.001645 | 0.002230 | 0.002060 |
| test_time_generator_v1_2.test | RUN | 0.185403 | 0.540735 | 0.590914 | 0.001626 | 0.001959 | 0.001754 |
| test_time_generator_v1_3.test | RUN | 0.203673 | 0.581889 | 0.681226 | 0.003565 | 0.003892 | 0.003454 |
| test_time_generator_v6.test | RUN | 0.190004 | 0.563503 | 0.640804 | 0.001666 | 0.002156 | 0.001950 |
| test_time_generator_v6_2.test | RUN | 0.187229 | 0.558361 | 0.595282 | 0.001404 | 0.002002 | 0.001761 |
| test_time_generator_v6_3.test | RUN | 0.199170 | 0.573344 | 0.665151 | 0.003757 | 0.003270 | 0.003243 |
| test_time_generator_v7.test | RUN | 0.177176 | 0.601013 | 0.618628 | 0.001352 | 0.001920 | 0.001517 |
| test_time_generator_v7_2.test | RUN | 0.167979 | 0.503503 | 0.554852 | 0.001366 | 0.001754 | 0.001415 |
| test_time_generator_v7_3.test | RUN | 0.168720 | 0.652167 | 0.568258 | 0.030166 | 0.030374 | 0.030306 |
| test_serialization.test | RUN | 0.317846 | 0.992119 | 1.052030 | 0.001803 | 0.001660 | 0.001598 |
| test_tagging.test | RUN | 0.172472 | 0.601547 | 0.571800 | 0.001357 | 0.001579 | 0.001649 |
| test_uuid_class.test | RUN | 0.182897 | 0.551170 | 0.610605 | 0.001416 | 0.001267 | 0.001243 |
| test_uuid_in_map.test | RUN | 0.206287 | 0.627433 | 0.683063 | 0.001807 | 0.001622 | 0.001510 |
| test_hash.test | RUN | 0.206804 | 0.561944 | 0.620988 | 0.001512 | 0.001705 | 0.001564 |
| test_hash_value.test | RUN | 0.148047 | 0.393204 | 0.445329 | 0.003710 | 0.004116 | 0.003964 |
| test_std_unordered.test | RUN | 0.191007 | 0.617723 | 0.632242 | 0.001483 | 0.001757 | 0.001490 |
| test_boost_unordered.test | RUN | 0.259749 | 0.817991 | 0.811205 | 0.001562 | 0.001513 | 0.001362 |
| test_detail_md5.test | RUN | 0.123921 | 0.388970 | 0.442048 | 0.001270 | 0.001632 | 0.001582 |
| test_detail_sha1.test | RUN | 0.117725 | 0.503183 | 0.409587 | 0.006865 | 0.007229 | 0.006340 |
| test_detail_endian.test | RUN | 0.091503 | 0.286017 | 0.297345 | 0.001267 | 0.001496 | 0.001525 |
| test_detail_chacha20.test | RUN | 0.099746 | 0.353794 | 0.344321 | 0.001360 | 0.001445 | 0.001247 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.087323 | 0.198733 | 0.262890 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.087354 | 0.201309 | 0.264982 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.150464 | 0.402670 | 0.457037 | 0.001504 | 0.001672 | 0.001464 |
| test_bench_random.test | RUN | 0.166511 | 0.510735 | 0.604248 | 0.307612 | 0.312543 | 0.310531 |
| test_entropy_error.test | RUN | 0.086424 | 0.247808 | 0.273469 | 0.001410 | 0.001564 | 0.001564 |
| test_detail_random_provider.test | RUN | 0.164953 | 0.409716 | 0.512752 | 0.002916 | 0.002982 | 0.002964 |
| test_constants.test | RUN | 0.119359 | 0.383481 | 0.376089 | 0.001244 | 0.001398 | 0.001298 |
| test_uuid_cx.test | COMPILE | 0.073055 | 0.145231 | 0.207508 | — | — | — |
| test_uuid_cx2.test | RUN | 0.130950 | 0.413839 | 0.446254 | 0.001348 | 0.001210 | 0.001288 |
| test_uuid_cx3.test | RUN | 0.116145 | 0.332163 | 0.402377 | 0.001163 | 0.001146 | 0.001388 |
| test_uuid_cx3_no_simd.test | RUN | 0.091893 | 0.320264 | 0.371693 | 0.001373 | 0.001489 | 0.001289 |
| test_hash_value_cx.test | RUN | 0.114274 | 0.304124 | 0.369310 | 0.001658 | 0.001208 | 0.001278 |
| test_string_generator_cx.test | RUN | 0.132040 | 0.262531 | 0.427315 | 0.001176 | 0.001184 | 0.001358 |
| test_string_generator_cx2.test | RUN | 0.159428 | 0.346392 | 0.482932 | 0.001316 | 0.001417 | 0.001452 |
| test_constants_cx.test | RUN | 0.111088 | 0.250063 | 0.347363 | 0.001442 | 0.001522 | 0.001539 |
| test_from_chars_cx.test | RUN | 0.136097 | 0.485068 | 0.456504 | 0.001648 | 0.001500 | 0.001397 |
| test_from_chars_cx2.test | RUN | 0.139277 | 0.589357 | 0.500471 | 0.001492 | 0.001641 | 0.001328 |
| test_to_chars_cx.test | RUN | 0.144556 | 0.568931 | 0.540069 | 0.001396 | 0.001586 | 0.001156 |
| test_uuid_from_string_cx.test | RUN | 0.148664 | 0.494257 | 0.528646 | 0.001193 | 0.001153 | 0.000947 |
| quick.test | RUN | 0.139007 | 0.342713 | 0.504805 | 0.001053 | 0.001122 | 0.001081 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.888×† | 0.872×, 0.904× | 1.122× |
| clang | 1.072×† | 1.153×, 0.991× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000857s | 0.000892s | 0.000860s | byte equality observed |
| test_alignment.test | 10 | 0.000858s | 0.000847s | 0.000870s | byte equality observed |
| test_alignment_2.test | 10 | 0.000883s | 0.000861s | 0.000859s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000871s | 0.000850s | 0.000915s | byte equality observed |
| test_bench_random.test | 1 | 0.323638s | 0.323555s | 0.358209s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001459s | 0.001412s | 0.001461s | byte equality observed |
| test_comparison.test | 10 | 0.000872s | 0.000846s | 0.000925s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000875s | 0.000844s | 0.000919s | byte equality observed |
| test_constants.test | 10 | 0.000855s | 0.000824s | 0.000902s | byte equality observed |
| test_constants_cx.test | 10 | 0.000833s | 0.000806s | 0.000888s | byte equality observed |
| test_data.test | 10 | 0.000829s | 0.000834s | 0.000892s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000824s | 0.000831s | 0.000898s | byte equality observed |
| test_detail_endian.test | 10 | 0.000833s | 0.000822s | 0.000919s | byte equality observed |
| test_detail_md5.test | 10 | 0.000851s | 0.000840s | 0.000905s | byte equality observed |
| test_detail_random_provider.test | 8 | 0.002409s | 0.002397s | 0.002485s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005415s | 0.005516s | 0.004724s | byte equality observed |
| test_entropy_error.test | 10 | 0.000917s | 0.000824s | 0.000912s | byte equality observed |
| test_from_chars.test | 10 | 0.000900s | 0.000821s | 0.000924s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000913s | 0.000814s | 0.000917s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000898s | 0.000816s | 0.000915s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000903s | 0.000806s | 0.000921s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000894s | 0.000816s | 0.000922s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000892s | 0.000815s | 0.000922s | byte equality observed |
| test_hash.test | 10 | 0.001474s | 0.001361s | 0.001453s | byte equality observed |
| test_hash_value.test | 7 | 0.003104s | 0.002800s | 0.003078s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000912s | 0.000839s | 0.000905s | byte equality observed |
| test_include1.test | 10 | 0.000425s | 0.000390s | 0.000917s | byte equality observed |
| test_io.test | 10 | 0.000986s | 0.000914s | 0.000989s | byte equality observed |
| test_io_2.test | 10 | 0.001008s | 0.000948s | 0.001028s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001012s | 0.000979s | 0.001024s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000979s | 0.000930s | 0.000985s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000923s | 0.000879s | 0.000906s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000928s | 0.000908s | 0.000965s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000929s | 0.000915s | 0.000963s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000928s | 0.000909s | 0.000953s | byte equality observed |
| test_namespaces.test | 10 | 0.000917s | 0.000886s | 0.000920s | byte equality observed |
| test_nil_generator.test | 10 | 0.000895s | 0.000852s | 0.000958s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000894s | 0.000863s | 0.000924s | byte equality observed |
| test_random_generator.test | 1 | 0.065451s | 0.061504s | 0.096763s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000891s | 0.000869s | 0.000923s | byte equality observed |
| test_serialization.test | 10 | 0.000983s | 0.000965s | 0.000997s | byte equality observed |
| test_std_unordered.test | 10 | 0.001529s | 0.001473s | 0.001677s | byte equality observed |
| test_string_generator.test | 10 | 0.000964s | 0.000925s | 0.000993s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000913s | 0.000897s | 0.000940s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000913s | 0.000889s | 0.000915s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000916s | 0.000881s | 0.000923s | byte equality observed |
| test_tagging.test | 10 | 0.001397s | 0.000903s | 0.001806s | byte equality observed |
| test_time_generator.test | 10 | 0.001289s | 0.000922s | 0.001649s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001319s | 0.001286s | 0.001446s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001122s | 0.001135s | 0.001163s | byte equality observed |
| test_time_generator_v1_3.test | 7 | 0.003052s | 0.003104s | 0.002994s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001324s | 0.001312s | 0.001432s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001133s | 0.001132s | 0.001160s | byte equality observed |
| test_time_generator_v6_3.test | 7 | 0.002963s | 0.003141s | 0.002847s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001328s | 0.001120s | 0.001413s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001396s | 0.001223s | 0.001341s | byte equality observed |
| test_time_generator_v7_3.test | 1 | 0.032045s | 0.031349s | 0.031573s | byte equality observed |
| test_to_chars.test | 10 | 0.000959s | 0.000884s | 0.000946s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000931s | 0.000889s | 0.000915s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000936s | 0.000910s | 0.000911s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000955s | 0.000904s | 0.000919s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000947s | 0.000907s | 0.000957s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000991s | 0.000926s | 0.001013s | byte equality observed |
| test_uuid.test | 10 | 0.000933s | 0.000935s | 0.000983s | byte equality observed |
| test_uuid_2.test | 10 | 0.000952s | 0.000889s | 0.000985s | byte equality observed |
| test_uuid_3.test | 10 | 0.000950s | 0.000920s | 0.000973s | byte equality observed |
| test_uuid_class.test | 10 | 0.000967s | 0.000921s | 0.001032s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000943s | 0.000889s | 0.000996s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000991s | 0.000888s | 0.000978s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000965s | 0.000906s | 0.000966s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000956s | 0.000902s | 0.000979s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000981s | 0.000892s | 0.000996s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001156s | 0.001011s | 0.001185s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001036s | 0.000941s | 0.001027s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000977s | 0.000905s | 0.000986s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000997s | 0.000892s | 0.000994s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000971s | 0.000893s | 0.000967s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
