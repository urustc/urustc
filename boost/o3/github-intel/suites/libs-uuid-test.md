# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.335737 | 0.808456 | 1.061534 | 0.000466 | 0.000530 | 0.001159 |
| test_uuid.test | RUN | 0.221749 | 0.674999 | 0.771189 | 0.001251 | 0.001296 | 0.001103 |
| test_uuid_no_simd.test | RUN | 0.209068 | 0.645610 | 0.689669 | 0.001348 | 0.001066 | 0.001077 |
| test_uuid_2.test | RUN | 0.147655 | 0.488771 | 0.517823 | 0.001195 | 0.001031 | 0.001005 |
| test_uuid_3.test | RUN | 0.118821 | 0.337444 | 0.418406 | 0.001236 | 0.001212 | 0.000968 |
| test_alignment.test | RUN | 0.114915 | 0.294473 | 0.361271 | 0.001366 | 0.001090 | 0.001054 |
| test_alignment_2.test | RUN | 0.113098 | 0.287917 | 0.355831 | 0.001094 | 0.001150 | 0.001134 |
| test_attribute_packed.test | RUN | 0.116294 | 0.299340 | 0.364287 | 0.001213 | 0.001351 | 0.000972 |
| test_pragma_pack.test | RUN | 0.114830 | 0.303025 | 0.366020 | 0.001281 | 0.001231 | 0.001028 |
| test_data.test | RUN | 0.139275 | 0.553069 | 0.522002 | 0.001219 | 0.001117 | 0.001137 |
| test_comparison.test | RUN | 0.195249 | 0.641754 | 0.716761 | 0.001225 | 0.001369 | 0.001124 |
| test_comparison_no_simd.test | RUN | 0.191855 | 0.731453 | 0.653455 | 0.001256 | 0.001274 | 0.001210 |
| test_io.test | RUN | 0.268316 | 1.248595 | 1.088423 | 0.001367 | 0.001322 | 0.001197 |
| test_io_no_simd.test | RUN | 0.271346 | 1.238196 | 1.035702 | 0.001263 | 0.001216 | 0.001254 |
| test_io_2.test | RUN | 0.204108 | 1.288806 | 0.764534 | 0.001197 | 0.001370 | 0.001311 |
| test_io_2_no_simd.test | RUN | 0.186596 | 1.212794 | 0.703795 | 0.001457 | 0.001285 | 0.001238 |
| test_to_chars.test | RUN | 0.188138 | 0.816331 | 0.711292 | 0.001342 | 0.001395 | 0.001256 |
| test_to_chars_no_simd.test | RUN | 0.180141 | 0.809439 | 0.680787 | 0.001306 | 0.001264 | 0.001179 |
| test_to_chars_2.test | RUN | 0.236118 | 1.500881 | 0.852195 | 0.001410 | 0.001264 | 0.001204 |
| test_to_chars_2_no_simd.test | RUN | 0.236423 | 1.579782 | 0.776815 | 0.001132 | 0.001107 | 0.001052 |
| test_to_chars_3.test | RUN | 0.149306 | 0.517404 | 0.515167 | 0.001275 | 0.001248 | 0.001065 |
| test_from_chars.test | RUN | 0.169342 | 0.750977 | 0.587916 | 0.001122 | 0.001165 | 0.001243 |
| test_from_chars_no_simd.test | RUN | 0.137284 | 0.599465 | 0.489136 | 0.001281 | 0.001443 | 0.001067 |
| test_from_chars_2.test | RUN | 0.158086 | 0.714982 | 0.569932 | 0.001189 | 0.001334 | 0.001080 |
| test_from_chars_2_no_simd.test | RUN | 0.131957 | 0.533913 | 0.468246 | 0.001176 | 0.001309 | 0.001060 |
| test_uuid_from_string.test | RUN | 0.190175 | 0.786075 | 0.698100 | 0.001240 | 0.001319 | 0.001047 |
| test_uuid_from_string_2.test | RUN | 0.164911 | 0.712286 | 0.592034 | 0.001596 | 0.001648 | 0.001286 |
| test_uuid_from_string_3.test | RUN | 0.171967 | 0.709048 | 0.602215 | 0.001142 | 0.001303 | 0.001141 |
| test_uuid_clock.test | RUN | 0.103311 | 0.285289 | 0.360350 | 0.001189 | 0.001229 | 0.001142 |
| test_nil_generator.test | RUN | 0.124331 | 0.337878 | 0.415276 | 0.001165 | 0.001256 | 0.001171 |
| test_string_generator.test | RUN | 0.159310 | 0.567647 | 0.585493 | 0.001364 | 0.001490 | 0.001211 |
| test_string_generator_2.test | RUN | 0.174967 | 0.793983 | 0.644141 | 0.001183 | 0.001151 | 0.001098 |
| test_random_generator.test | RUN | 0.262513 | 1.530128 | 0.992240 | 0.004230 | 0.004276 | 0.004151 |
| test_random_generator_2.test | RUN | 0.187324 | 0.589415 | 0.663034 | 0.001166 | 0.001266 | 0.001156 |
| test_name_generator.test | RUN | 0.182479 | 1.999874 | 0.718409 | 0.001212 | 0.001282 | 0.001002 |
| test_namespaces.test | RUN | 0.137226 | 0.420458 | 0.475459 | 0.001395 | 0.001265 | 0.001024 |
| test_name_generator_md5.test | RUN | 0.182183 | 0.945931 | 0.703923 | 0.001268 | 0.001327 | 0.001139 |
| test_name_generator_sha1.test | RUN | 0.171488 | 2.954883 | 0.683670 | 0.001320 | 0.001345 | 0.001148 |
| test_time_generator.test | RUN | 0.186189 | 0.580122 | 0.653742 | 0.001179 | 0.001448 | 0.001107 |
| test_time_generator_v1.test | RUN | 0.204884 | 0.649197 | 0.716439 | 0.001613 | 0.001690 | 0.001546 |
| test_time_generator_v1_2.test | RUN | 0.197581 | 0.609036 | 0.668696 | 0.001591 | 0.001720 | 0.001453 |
| test_time_generator_v1_3.test | RUN | 0.221967 | 0.637402 | 0.755719 | 0.004764 | 0.003294 | 0.005395 |
| test_time_generator_v6.test | RUN | 0.210479 | 0.643209 | 0.716274 | 0.001608 | 0.001720 | 0.001577 |
| test_time_generator_v6_2.test | RUN | 0.200330 | 0.604312 | 0.682589 | 0.001462 | 0.001567 | 0.001336 |
| test_time_generator_v6_3.test | RUN | 0.227527 | 0.637601 | 0.771131 | 0.003199 | 0.003258 | 0.004038 |
| test_time_generator_v7.test | RUN | 0.200508 | 0.637397 | 0.700713 | 0.001490 | 0.001500 | 0.001296 |
| test_time_generator_v7_2.test | RUN | 0.186013 | 0.565222 | 0.641364 | 0.001260 | 0.001259 | 0.001347 |
| test_time_generator_v7_3.test | RUN | 0.186898 | 0.727112 | 0.646745 | 0.002715 | 0.003007 | 0.002787 |
| test_serialization.test | RUN | 0.330839 | 1.091708 | 1.216076 | 0.001309 | 0.001148 | 0.001281 |
| test_tagging.test | RUN | 0.190449 | 0.680546 | 0.657416 | 0.001137 | 0.001127 | 0.001099 |
| test_uuid_class.test | RUN | 0.195854 | 0.602463 | 0.684651 | 0.001075 | 0.001320 | 0.001094 |
| test_uuid_in_map.test | RUN | 0.212683 | 0.703853 | 0.748047 | 0.001296 | 0.001107 | 0.001086 |
| test_hash.test | RUN | 0.215365 | 0.632495 | 0.696096 | 0.001326 | 0.001279 | 0.001100 |
| test_hash_value.test | RUN | 0.154187 | 0.440303 | 0.527225 | 0.004307 | 0.004212 | 0.003914 |
| test_std_unordered.test | RUN | 0.206060 | 0.714071 | 0.704343 | 0.001279 | 0.001287 | 0.001140 |
| test_boost_unordered.test | RUN | 0.293297 | 0.908039 | 0.894403 | 0.001305 | 0.001393 | 0.001064 |
| test_detail_md5.test | RUN | 0.139011 | 0.444639 | 0.505976 | 0.001119 | 0.001308 | 0.001091 |
| test_detail_sha1.test | RUN | 0.128987 | 0.568160 | 0.459631 | 0.008022 | 0.008273 | 0.006667 |
| test_detail_endian.test | RUN | 0.101181 | 0.321199 | 0.341405 | 0.001138 | 0.001174 | 0.001018 |
| test_detail_chacha20.test | RUN | 0.110068 | 0.398035 | 0.359545 | 0.001308 | 0.000979 | 0.001172 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.094671 | 0.219147 | 0.287154 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.094355 | 0.223262 | 0.279259 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.161061 | 0.445233 | 0.498596 | 0.001260 | 0.001375 | 0.001058 |
| test_bench_random.test | RUN | 0.181628 | 0.584179 | 0.672731 | 0.016745 | 0.016755 | 0.016709 |
| test_entropy_error.test | RUN | 0.087554 | 0.261785 | 0.305015 | 0.001148 | 0.001305 | 0.001139 |
| test_detail_random_provider.test | RUN | 0.174670 | 0.448351 | 0.575428 | 0.001325 | 0.001261 | 0.001067 |
| test_constants.test | RUN | 0.137609 | 0.427168 | 0.465938 | 0.001127 | 0.001343 | 0.001034 |
| test_uuid_cx.test | COMPILE | 0.079998 | 0.193483 | 0.229325 | — | — | — |
| test_uuid_cx2.test | RUN | 0.146389 | 0.484425 | 0.506346 | 0.001350 | 0.001186 | 0.001084 |
| test_uuid_cx3.test | RUN | 0.132841 | 0.370567 | 0.457460 | 0.001126 | 0.001224 | 0.001122 |
| test_uuid_cx3_no_simd.test | RUN | 0.125282 | 0.352409 | 0.405529 | 0.001123 | 0.001242 | 0.000958 |
| test_hash_value_cx.test | RUN | 0.120651 | 0.334421 | 0.394645 | 0.001013 | 0.001342 | 0.001024 |
| test_string_generator_cx.test | RUN | 0.140109 | 0.427217 | 0.471745 | 0.001176 | 0.001226 | 0.001085 |
| test_string_generator_cx2.test | RUN | 0.194325 | 0.520167 | 0.544318 | 0.001182 | 0.001350 | 0.000988 |
| test_constants_cx.test | RUN | 0.120676 | 0.290229 | 0.375708 | 0.001127 | 0.001299 | 0.000995 |
| test_from_chars_cx.test | RUN | 0.154959 | 0.564230 | 0.500573 | 0.001215 | 0.001342 | 0.001055 |
| test_from_chars_cx2.test | RUN | 0.159399 | 0.695127 | 0.566897 | 0.001248 | 0.001262 | 0.000976 |
| test_to_chars_cx.test | RUN | 0.160072 | 0.648327 | 0.599998 | 0.001274 | 0.001202 | 0.000772 |
| test_uuid_from_string_cx.test | RUN | 0.166757 | 0.652372 | 0.595623 | 0.000869 | 0.000905 | 0.000860 |
| quick.test | RUN | 0.174372 | 0.488065 | 0.580055 | 0.000868 | 0.000923 | 0.000722 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.006×, 1.009× | 1.006× |
| clang | 1.005× | 1.002×, 1.008× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000810s | 0.000803s | 0.000759s | byte equality observed |
| test_alignment.test | 10 | 0.000783s | 0.000781s | 0.000779s | byte equality observed |
| test_alignment_2.test | 10 | 0.000773s | 0.000805s | 0.000780s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000743s | 0.000723s | 0.000762s | byte equality observed |
| test_bench_random.test | 2 | 0.016306s | 0.016313s | 0.016282s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000785s | 0.000771s | 0.000784s | byte equality observed |
| test_comparison.test | 10 | 0.000745s | 0.000720s | 0.000750s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000776s | 0.000748s | 0.000762s | byte equality observed |
| test_constants.test | 10 | 0.000789s | 0.000772s | 0.000772s | byte equality observed |
| test_constants_cx.test | 10 | 0.000765s | 0.000754s | 0.000801s | byte equality observed |
| test_data.test | 10 | 0.000794s | 0.000761s | 0.000806s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000791s | 0.000784s | 0.000814s | byte equality observed |
| test_detail_endian.test | 10 | 0.000779s | 0.000773s | 0.000834s | byte equality observed |
| test_detail_md5.test | 10 | 0.000825s | 0.000783s | 0.000836s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000795s | 0.000779s | 0.000782s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005407s | 0.006345s | 0.005629s | byte equality observed |
| test_entropy_error.test | 10 | 0.000735s | 0.000738s | 0.000742s | byte equality observed |
| test_from_chars.test | 10 | 0.000763s | 0.000730s | 0.000746s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000812s | 0.000797s | 0.000799s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000802s | 0.000805s | 0.000796s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000813s | 0.000796s | 0.000791s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000806s | 0.000769s | 0.000785s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000799s | 0.000793s | 0.000811s | byte equality observed |
| test_hash.test | 10 | 0.000796s | 0.000800s | 0.000797s | byte equality observed |
| test_hash_value.test | 6 | 0.003223s | 0.003168s | 0.003127s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000742s | 0.000742s | 0.000749s | byte equality observed |
| test_include1.test | 10 | 0.000351s | 0.000350s | 0.000731s | byte equality observed |
| test_io.test | 10 | 0.000850s | 0.000812s | 0.000841s | byte equality observed |
| test_io_2.test | 10 | 0.000881s | 0.000877s | 0.000858s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000891s | 0.000899s | 0.000892s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000842s | 0.000841s | 0.000842s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000797s | 0.000802s | 0.000785s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000829s | 0.000822s | 0.000817s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000841s | 0.000817s | 0.000821s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000845s | 0.000823s | 0.000811s | byte equality observed |
| test_namespaces.test | 10 | 0.000835s | 0.000799s | 0.000788s | byte equality observed |
| test_nil_generator.test | 10 | 0.000811s | 0.000805s | 0.000785s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000741s | 0.000763s | 0.000758s | byte equality observed |
| test_random_generator.test | 6 | 0.003801s | 0.003787s | 0.003797s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000752s | 0.000734s | 0.000751s | byte equality observed |
| test_serialization.test | 10 | 0.000830s | 0.000827s | 0.000838s | byte equality observed |
| test_std_unordered.test | 10 | 0.000843s | 0.000846s | 0.000880s | byte equality observed |
| test_string_generator.test | 10 | 0.000844s | 0.000833s | 0.000889s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000821s | 0.000827s | 0.000808s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000802s | 0.000793s | 0.000781s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000789s | 0.000780s | 0.000785s | byte equality observed |
| test_tagging.test | 10 | 0.000794s | 0.000784s | 0.000804s | byte equality observed |
| test_time_generator.test | 10 | 0.000801s | 0.000813s | 0.000799s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001125s | 0.001194s | 0.001231s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000996s | 0.001035s | 0.001028s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004374s | 0.004349s | 0.004233s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001141s | 0.001204s | 0.001240s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.000997s | 0.001033s | 0.001024s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004559s | 0.004470s | 0.004493s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000979s | 0.001031s | 0.001035s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000836s | 0.000827s | 0.000842s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002337s | 0.002343s | 0.002364s | byte equality observed |
| test_to_chars.test | 10 | 0.000795s | 0.000798s | 0.000802s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000776s | 0.000773s | 0.000754s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000818s | 0.000799s | 0.000805s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000809s | 0.000799s | 0.000783s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000801s | 0.000808s | 0.000771s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000821s | 0.000838s | 0.000832s | byte equality observed |
| test_uuid.test | 10 | 0.000776s | 0.000819s | 0.000816s | byte equality observed |
| test_uuid_2.test | 10 | 0.000789s | 0.000802s | 0.000774s | byte equality observed |
| test_uuid_3.test | 10 | 0.000776s | 0.000804s | 0.000798s | byte equality observed |
| test_uuid_class.test | 10 | 0.000803s | 0.000831s | 0.000801s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000766s | 0.000797s | 0.000798s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000806s | 0.000785s | 0.000814s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000818s | 0.000809s | 0.000826s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000808s | 0.000760s | 0.000822s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000814s | 0.000808s | 0.000817s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000947s | 0.000936s | 0.000958s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000856s | 0.000846s | 0.000850s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000784s | 0.000779s | 0.000803s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000810s | 0.000814s | 0.000794s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000771s | 0.000770s | 0.000807s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
