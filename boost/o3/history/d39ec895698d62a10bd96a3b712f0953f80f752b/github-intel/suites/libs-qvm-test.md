# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.209936 | 0.568164 | 0.596406 | 0.001842 | 0.001584 | 0.001490 |
| mat_traits_array_test.test | RUN | 0.159634 | 0.564322 | 0.465862 | 0.001192 | 0.001209 | 0.001129 |
| mat_traits_std_array_test.test | RUN | 0.158469 | 0.423833 | 0.464566 | 0.001531 | 0.001283 | 0.001321 |
| vec_traits_array_test.test | RUN | 0.138766 | 0.430958 | 0.392669 | 0.001252 | 0.001406 | 0.000990 |
| vec_traits_gnuc_test.test | RUN | 0.260655 | 0.513863 | 0.741711 | 0.001417 | 0.001338 | 0.001218 |
| vec_traits_std_array_test.test | RUN | 0.138393 | 0.331047 | 0.390113 | 0.001418 | 0.001365 | 0.001058 |
| quat_traits_array_test.test | RUN | 0.136989 | 0.453396 | 0.383273 | 0.001253 | 0.001129 | 0.001172 |
| quat_traits_std_array_test.test | RUN | 0.136176 | 0.331533 | 0.387105 | 0.001109 | 0.001241 | 0.001116 |
| access_m_test.test | RUN | 0.222658 | 0.802221 | 0.883428 | 0.001374 | 0.001361 | 0.001186 |
| access_m_fail1.test | COMPILE_FAIL | 0.021474 | 0.032818 | 0.057315 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.020191 | 0.033742 | 0.056073 | — | — | — |
| access_q_test.test | RUN | 0.186835 | 0.416870 | 0.537619 | 0.001245 | 0.001330 | 0.001222 |
| access_q_fail.test | COMPILE_FAIL | 0.015890 | 0.026080 | 0.048913 | — | — | — |
| access_v_test.test | RUN | 0.185528 | 0.427194 | 0.530295 | 0.001148 | 0.001189 | 0.001269 |
| access_v_fail1.test | COMPILE_FAIL | 0.014431 | 0.024881 | 0.042307 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.013323 | 0.024924 | 0.044716 | — | — | — |
| assign_test.test | RUN | 0.276449 | 0.670195 | 0.963649 | 0.001191 | 0.001362 | 0.001242 |
| to_string_test.test | RUN | 0.335113 | 1.145354 | 5.660323 | 0.001230 | 0.001376 | 0.001218 |
| cmp_vv_test.test | RUN | 0.221128 | 0.552194 | 0.631998 | 0.001204 | 0.001278 | 0.001099 |
| cross_test.test | RUN | 0.222570 | 0.503130 | 0.623744 | 0.001254 | 0.001252 | 0.001164 |
| div_eq_vs_test.test | RUN | 0.208490 | 0.456984 | 0.617191 | 0.001320 | 0.001196 | 0.001171 |
| div_vs_test.test | RUN | 0.222279 | 0.581416 | 0.654847 | 0.001198 | 0.001351 | 0.001245 |
| dot_vv_test.test | RUN | 0.212823 | 0.507386 | 0.610148 | 0.001147 | 0.001248 | 0.001192 |
| eq_vv_test.test | RUN | 0.236640 | 0.580325 | 0.682062 | 0.001287 | 0.001285 | 0.001159 |
| mag_v_test.test | RUN | 0.209828 | 0.473789 | 0.595352 | 0.001467 | 0.001171 | 0.001256 |
| mag_sqr_v_test.test | RUN | 0.211835 | 0.464390 | 0.573351 | 0.001355 | 0.001206 | 0.001133 |
| minus_v_test.test | RUN | 0.213514 | 0.548113 | 0.651577 | 0.001295 | 0.001163 | 0.001265 |
| minus_eq_vv_test.test | RUN | 0.210846 | 0.520900 | 0.617362 | 0.001249 | 0.001228 | 0.001178 |
| minus_vv_test.test | RUN | 0.220963 | 0.570753 | 0.662690 | 0.001536 | 0.001172 | 0.001180 |
| mul_eq_vs_test.test | RUN | 0.208388 | 0.462738 | 0.627219 | 0.001246 | 0.001309 | 0.001215 |
| mul_vs_test.test | RUN | 0.224129 | 0.585929 | 0.654521 | 0.001183 | 0.001279 | 0.001181 |
| mul_sv_test.test | RUN | 0.221542 | 0.577653 | 0.667369 | 0.001272 | 0.001207 | 0.001260 |
| mul_vm_test.test | RUN | 0.306347 | 1.034797 | 1.038701 | 0.001319 | 0.001320 | 0.001300 |
| normalize_v_test.test | RUN | 0.225571 | 0.712827 | 0.680495 | 0.001450 | 0.001287 | 0.001252 |
| plus_eq_vv_test.test | RUN | 0.211035 | 0.529636 | 0.590821 | 0.001382 | 0.001180 | 0.001283 |
| plus_vv_test.test | RUN | 0.220058 | 0.574129 | 0.658290 | 0.001126 | 0.001320 | 0.001127 |
| scalar_cast_v_test.test | RUN | 0.200410 | 0.419247 | 0.554850 | 0.001193 | 0.001155 | 0.001144 |
| vec_index_test.test | RUN | 0.177258 | 0.433833 | 0.519392 | 0.001297 | 0.001136 | 0.001272 |
| vec_register_test.test | RUN | 0.118500 | 0.391763 | 0.382416 | 0.001433 | 0.001232 | 0.001190 |
| cmp_mm_test.test | RUN | 0.381594 | 1.266415 | 1.369600 | 0.001426 | 0.001158 | 0.001132 |
| determinant_test.test | RUN | 0.244890 | 0.653077 | 0.717292 | 0.001300 | 0.001213 | 0.001430 |
| div_eq_ms_test.test | RUN | 0.248774 | 0.585686 | 0.837863 | 0.001138 | 0.001277 | 0.001368 |
| div_ms_test.test | RUN | 0.292222 | 0.955669 | 0.992201 | 0.001340 | 0.001289 | 0.001044 |
| eq_mm_test.test | RUN | 0.373553 | 1.166585 | 1.293840 | 0.001426 | 0.001179 | 0.001154 |
| minus_m_test.test | RUN | 0.288212 | 0.946051 | 0.978565 | 0.001355 | 0.001189 | 0.001123 |
| minus_eq_mm_test.test | RUN | 0.270754 | 0.869985 | 0.918690 | 0.001319 | 0.001222 | 0.001235 |
| minus_mm_test.test | RUN | 0.310640 | 1.097781 | 1.081987 | 0.001392 | 0.001308 | 0.001383 |
| mul_eq_mm_test.test | RUN | 0.254206 | 0.805075 | 0.806520 | 0.001407 | 0.001258 | 0.001377 |
| mul_eq_ms_test.test | RUN | 0.251289 | 0.591187 | 0.828813 | 0.001229 | 0.001239 | 0.001209 |
| mul_mm_test.test | RUN | 0.375103 | 1.816420 | 1.342598 | 0.001308 | 0.001224 | 0.001099 |
| mul_ms_test.test | RUN | 0.290821 | 0.966730 | 1.039793 | 0.001251 | 0.001154 | 0.001232 |
| mul_sm_test.test | RUN | 0.297843 | 0.961048 | 1.027536 | 0.001365 | 0.001371 | 0.001361 |
| mul_mv_test.test | RUN | 0.309639 | 1.015136 | 1.040930 | 0.001328 | 0.001221 | 0.001200 |
| inverse_m_test.test | RUN | 0.420951 | 1.892729 | 1.483025 | 0.001428 | 0.001370 | 0.001330 |
| plus_eq_mm_test.test | RUN | 0.274115 | 0.881478 | 0.917904 | 0.001371 | 0.001221 | 0.001210 |
| plus_mm_test.test | RUN | 0.303310 | 1.104079 | 1.068656 | 0.001286 | 0.001211 | 0.001292 |
| scalar_cast_m_test.test | RUN | 0.227991 | 0.490414 | 0.667867 | 0.001410 | 0.001226 | 0.001275 |
| mat_index_test.test | RUN | 0.190795 | 0.470087 | 0.571673 | 0.001432 | 0.001306 | 0.001217 |
| cmp_qq_test.test | RUN | 0.204360 | 0.435940 | 0.541030 | 0.001435 | 0.001168 | 0.001336 |
| conjugate_test.test | RUN | 0.206871 | 0.451600 | 0.578452 | 0.001310 | 0.001338 | 0.001272 |
| normalize_q_test.test | RUN | 0.210117 | 0.502927 | 0.597974 | 0.001458 | 0.001366 | 0.001226 |
| div_eq_qs_test.test | RUN | 0.202007 | 0.429870 | 0.557468 | 0.001177 | 0.001256 | 0.001358 |
| div_qs_test.test | RUN | 0.205254 | 0.442635 | 0.570366 | 0.001427 | 0.001128 | 0.001381 |
| dot_qq_test.test | RUN | 0.208650 | 0.438079 | 0.590273 | 0.001369 | 0.001276 | 0.001166 |
| eq_qq_test.test | RUN | 0.209569 | 0.459415 | 0.584340 | 0.001385 | 0.001347 | 0.001171 |
| inverse_q_test.test | RUN | 0.247563 | 0.611521 | 0.724003 | 0.001535 | 0.001207 | 0.001263 |
| mag_q_test.test | RUN | 0.209815 | 0.453278 | 0.566315 | 0.001538 | 0.001216 | 0.001167 |
| mag_sqr_q_test.test | RUN | 0.212387 | 0.448152 | 0.574700 | 0.001338 | 0.001368 | 0.001281 |
| minus_q_test.test | RUN | 0.198185 | 0.451242 | 0.575762 | 0.001257 | 0.001259 | 0.001170 |
| minus_eq_qq_test.test | RUN | 0.205768 | 0.454398 | 0.566620 | 0.001356 | 0.001317 | 0.001120 |
| minus_qq_test.test | RUN | 0.205384 | 0.466448 | 0.574837 | 0.001309 | 0.001173 | 0.001129 |
| mul_eq_qs_test.test | RUN | 0.206199 | 0.424245 | 0.564626 | 0.001437 | 0.001216 | 0.001279 |
| mul_qs_test.test | RUN | 0.199658 | 0.462262 | 0.575355 | 0.001192 | 0.001290 | 0.001163 |
| mul_qv_test.test | RUN | 0.254051 | 0.618728 | 0.736124 | 0.001423 | 0.001093 | 0.001306 |
| mul_qq_test.test | RUN | 0.243428 | 0.620333 | 0.720020 | 0.001317 | 0.001219 | 0.001215 |
| mul_eq_qq_test.test | RUN | 0.246318 | 0.633967 | 0.724736 | 0.001153 | 0.001254 | 0.001265 |
| plus_eq_qq_test.test | RUN | 0.201395 | 0.445548 | 0.573129 | 0.001394 | 0.001371 | 0.001200 |
| plus_qq_test.test | RUN | 0.204201 | 0.456911 | 0.578472 | 0.001398 | 0.001290 | 0.001104 |
| scalar_cast_q_test.test | RUN | 0.204107 | 0.420941 | 0.567362 | 0.001402 | 0.001195 | 0.001135 |
| slerp_test.test | RUN | 0.225945 | 0.887456 | 0.693066 | 0.015391 | 0.012946 | 0.013007 |
| convert_to_test.test | RUN | 0.297297 | 0.801828 | 1.074754 | 0.001294 | 0.001120 | 0.001194 |
| rot_mat_test.test | RUN | 0.560763 | 3.691220 | 3.337817 | 0.031232 | 0.032728 | 0.033699 |
| rot_quat_test.test | RUN | 0.253189 | 0.748038 | 0.745045 | 0.001537 | 0.001231 | 0.001265 |
| rotx_mat_test.test | RUN | 0.275884 | 0.956820 | 0.992084 | 0.001257 | 0.001206 | 0.001436 |
| rotx_quat_test.test | RUN | 0.249769 | 0.624967 | 0.717088 | 0.001015 | 0.001319 | 0.001336 |
| roty_mat_test.test | RUN | 0.274842 | 0.987183 | 0.942424 | 0.001504 | 0.001309 | 0.001303 |
| roty_quat_test.test | RUN | 0.249854 | 0.625388 | 0.718273 | 0.001458 | 0.001199 | 0.001286 |
| rotz_mat_test.test | RUN | 0.273660 | 1.078609 | 1.047432 | 0.001229 | 0.001267 | 0.001257 |
| rotz_quat_test.test | RUN | 0.240799 | 0.623052 | 0.697393 | 0.001276 | 0.001167 | 0.001186 |
| zero_vec_test.test | RUN | 0.214593 | 0.553927 | 0.597137 | 0.001378 | 0.001105 | 0.001248 |
| zero_mat_test.test | RUN | 0.256563 | 0.915632 | 0.840744 | 0.001272 | 0.001149 | 0.001368 |
| zero_quat_test.test | RUN | 0.198204 | 0.441778 | 0.550238 | 0.001610 | 0.001141 | 0.001167 |
| identity_mat_test.test | RUN | 0.239717 | 0.666080 | 0.732173 | 0.001244 | 0.001142 | 0.001147 |
| identity_quat_test.test | RUN | 0.210385 | 0.433343 | 0.566316 | 0.001462 | 0.001249 | 0.001175 |
| col_test.test | RUN | 0.392368 | 1.398033 | 1.629326 | 0.001174 | 0.001076 | 0.001213 |
| col_mat_test.test | RUN | 0.254915 | 0.621177 | 0.755322 | 0.001483 | 0.001326 | 0.001341 |
| neg_col_test.test | RUN | 0.287314 | 0.878816 | 0.976754 | 0.001402 | 0.001300 | 0.001120 |
| neg_row_test.test | RUN | 0.295140 | 0.896756 | 0.976574 | 0.001212 | 0.001357 | 0.001246 |
| del_col_test.test | RUN | 0.293480 | 0.981147 | 1.029454 | 0.001342 | 0.001251 | 0.001255 |
| del_row_test.test | RUN | 0.300064 | 0.952781 | 1.006163 | 0.001315 | 0.001363 | 0.001276 |
| del_row_col_test.test | RUN | 0.436179 | 1.790819 | 1.877700 | 0.001514 | 0.001183 | 0.001232 |
| swap_cols_test.test | RUN | 0.534489 | 2.384272 | 2.296335 | 0.001180 | 0.001181 | 0.001221 |
| swap_rows_test.test | RUN | 0.561923 | 2.542288 | 2.331555 | 0.001183 | 0.001164 | 0.001175 |
| diag_test.test | RUN | 0.266752 | 0.647767 | 0.883495 | 0.001283 | 0.001215 | 0.001432 |
| diag_mat_test.test | RUN | 0.264288 | 0.631062 | 0.780456 | 0.001567 | 0.001163 | 0.001259 |
| row_test.test | RUN | 0.385974 | 1.379476 | 1.613263 | 0.001269 | 0.001266 | 0.001202 |
| row_mat_test.test | RUN | 0.252969 | 0.600360 | 0.769375 | 0.001582 | 0.001170 | 0.001241 |
| transpose_test.test | RUN | 0.296547 | 0.938232 | 1.041876 | 0.001242 | 0.001340 | 0.001164 |
| translation_test.test | RUN | 0.236866 | 0.594280 | 0.770170 | 0.001270 | 0.001194 | 0.001188 |
| translation_mat_test.test | RUN | 0.263130 | 0.610114 | 0.844864 | 0.001630 | 0.001190 | 0.001126 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.087339 | 0.166701 | 0.221451 | — | — | — |
| swizzle2_test2.test | RUN | 0.109630 | 0.254526 | 0.317883 | 0.001462 | 0.001328 | 0.001297 |
| swizzle2_test3.test | RUN | 0.108578 | 0.255016 | 0.316665 | 0.001284 | 0.001138 | 0.001181 |
| swizzle2_test4.test | RUN | 0.108505 | 0.259474 | 0.299814 | 0.001223 | 0.001264 | 0.001234 |
| swizzle2_test.test | RUN | 0.348370 | 0.693909 | 0.975531 | 0.001392 | 0.001175 | 0.001269 |
| swizzle3_test2.test | RUN | 0.121102 | 0.276870 | 0.346469 | 0.001341 | 0.001302 | 0.001358 |
| swizzle3_test3.test | RUN | 0.121803 | 0.274208 | 0.344297 | 0.001344 | 0.001310 | 0.001197 |
| swizzle3_test4.test | RUN | 0.120626 | 0.271835 | 0.343881 | 0.001026 | 0.001319 | 0.001123 |
| swizzle3_test.test | RUN | 0.342597 | 0.711408 | 0.958588 | 0.001244 | 0.001131 | 0.001161 |
| swizzle4_test2.test | RUN | 0.204389 | 0.377449 | 0.545790 | 0.001268 | 0.001180 | 0.001211 |
| swizzle4_test3.test | RUN | 0.202129 | 0.384804 | 0.551673 | 0.001242 | 0.001294 | 0.001182 |
| swizzle4_test4.test | RUN | 0.205976 | 0.391466 | 0.533829 | 0.001348 | 0.001162 | 0.001143 |
| swizzle4_test.test | RUN | 0.357056 | 0.779615 | 1.021514 | 0.001169 | 0.001229 | 0.001218 |
| deduce_scalar_test.test | COMPILE | 0.016355 | 0.035590 | 0.054396 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.133547 | 0.298818 | 0.362866 | 0.001495 | 0.001105 | 0.001162 |
| deduce_scalar_mv_test.test | RUN | 0.159575 | 0.341697 | 0.452113 | 0.001140 | 0.001146 | 0.001276 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.014199 | 0.022516 | 0.042535 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.015590 | 0.032859 | 0.047580 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.016386 | 0.032501 | 0.047799 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.016000 | 0.030740 | 0.046609 | — | — | — |
| interop_test.test | RUN | 0.163511 | 0.431547 | 0.626273 | 0.000590 | 0.000505 | 0.001378 |
| transform_test.test | RUN | 0.294011 | 0.557077 | 0.830962 | 0.001022 | 0.000813 | 0.000911 |
| projection_test.test | RUN | 0.207824 | 0.483272 | 0.582651 | 0.000946 | 0.000893 | 0.000899 |
| scalar_traits_test.test | COMPILE | 0.016203 | 0.033491 | 0.050588 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.979×, 0.990× | 1.003× |
| clang | 1.021× | 1.022×, 1.020× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000788s | 0.000796s | 0.000806s | byte equality observed |
| access_q_test.test | 10 | 0.000785s | 0.000775s | 0.000818s | byte equality observed |
| access_v_test.test | 10 | 0.000802s | 0.000802s | 0.000821s | byte equality observed |
| assign_test.test | 10 | 0.000793s | 0.000802s | 0.000813s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000831s | 0.000820s | 0.000818s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000801s | 0.000775s | 0.000803s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000831s | 0.000786s | 0.000814s | byte equality observed |
| col_mat_test.test | 10 | 0.000807s | 0.000795s | 0.000822s | byte equality observed |
| col_test.test | 10 | 0.000807s | 0.000808s | 0.000830s | byte equality observed |
| conjugate_test.test | 10 | 0.000819s | 0.000782s | 0.000813s | byte equality observed |
| convert_to_test.test | 10 | 0.000849s | 0.000810s | 0.000817s | byte equality observed |
| cross_test.test | 10 | 0.000809s | 0.000792s | 0.000833s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000804s | 0.000796s | 0.000813s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000796s | 0.000787s | 0.000815s | byte equality observed |
| del_col_test.test | 10 | 0.000826s | 0.000825s | 0.000814s | byte equality observed |
| del_row_col_test.test | 10 | 0.000814s | 0.000821s | 0.000817s | byte equality observed |
| del_row_test.test | 10 | 0.000781s | 0.000783s | 0.000770s | byte equality observed |
| determinant_test.test | 10 | 0.000804s | 0.000822s | 0.000804s | byte equality observed |
| diag_mat_test.test | 10 | 0.000795s | 0.000818s | 0.000792s | byte equality observed |
| diag_test.test | 10 | 0.000803s | 0.000787s | 0.000785s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000816s | 0.000780s | 0.000805s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000834s | 0.000790s | 0.000817s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000821s | 0.000805s | 0.000803s | byte equality observed |
| div_ms_test.test | 10 | 0.000802s | 0.000807s | 0.000820s | byte equality observed |
| div_qs_test.test | 10 | 0.000795s | 0.000802s | 0.000790s | byte equality observed |
| div_vs_test.test | 10 | 0.000818s | 0.000801s | 0.000806s | byte equality observed |
| dot_qq_test.test | 10 | 0.000810s | 0.000804s | 0.000811s | byte equality observed |
| dot_vv_test.test | 10 | 0.000814s | 0.000788s | 0.000814s | byte equality observed |
| eq_mm_test.test | 10 | 0.000797s | 0.000829s | 0.000821s | byte equality observed |
| eq_qq_test.test | 10 | 0.000793s | 0.000798s | 0.000815s | byte equality observed |
| eq_vv_test.test | 10 | 0.000801s | 0.000800s | 0.000824s | byte equality observed |
| identity_mat_test.test | 10 | 0.000778s | 0.000780s | 0.000823s | byte equality observed |
| identity_quat_test.test | 10 | 0.000790s | 0.000796s | 0.000812s | byte equality observed |
| interop_test.test | 10 | 0.000368s | 0.000367s | 0.000790s | byte equality observed |
| inverse_m_test.test | 10 | 0.000841s | 0.000824s | 0.000836s | byte equality observed |
| inverse_q_test.test | 10 | 0.000797s | 0.000772s | 0.000790s | byte equality observed |
| mag_q_test.test | 10 | 0.000802s | 0.000786s | 0.000804s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000786s | 0.000781s | 0.000790s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000782s | 0.000785s | 0.000813s | byte equality observed |
| mag_v_test.test | 10 | 0.000800s | 0.000796s | 0.000809s | byte equality observed |
| mat_index_test.test | 10 | 0.000811s | 0.000816s | 0.000795s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000807s | 0.000790s | 0.000799s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000796s | 0.000771s | 0.000787s | byte equality observed |
| math_test.test | 10 | 0.001179s | 0.001179s | 0.001058s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000804s | 0.000788s | 0.000794s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000823s | 0.000775s | 0.000775s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000812s | 0.000780s | 0.000802s | byte equality observed |
| minus_m_test.test | 10 | 0.000809s | 0.000796s | 0.000806s | byte equality observed |
| minus_mm_test.test | 10 | 0.000793s | 0.000837s | 0.000806s | byte equality observed |
| minus_q_test.test | 10 | 0.000778s | 0.000820s | 0.000790s | byte equality observed |
| minus_qq_test.test | 10 | 0.000788s | 0.000816s | 0.000827s | byte equality observed |
| minus_v_test.test | 10 | 0.000796s | 0.000793s | 0.000779s | byte equality observed |
| minus_vv_test.test | 10 | 0.000806s | 0.000811s | 0.000788s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000786s | 0.000803s | 0.000809s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000809s | 0.000773s | 0.000811s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000823s | 0.000778s | 0.000803s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000801s | 0.000798s | 0.000789s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000807s | 0.000784s | 0.000819s | byte equality observed |
| mul_mm_test.test | 10 | 0.000824s | 0.000794s | 0.000832s | byte equality observed |
| mul_ms_test.test | 10 | 0.000834s | 0.000801s | 0.000795s | byte equality observed |
| mul_mv_test.test | 10 | 0.000810s | 0.000792s | 0.000784s | byte equality observed |
| mul_qq_test.test | 10 | 0.000810s | 0.000838s | 0.000803s | byte equality observed |
| mul_qs_test.test | 10 | 0.000800s | 0.000803s | 0.000817s | byte equality observed |
| mul_qv_test.test | 10 | 0.000831s | 0.000819s | 0.000823s | byte equality observed |
| mul_sm_test.test | 10 | 0.000819s | 0.000818s | 0.000812s | byte equality observed |
| mul_sv_test.test | 10 | 0.000786s | 0.000787s | 0.000812s | byte equality observed |
| mul_vm_test.test | 10 | 0.000795s | 0.000794s | 0.000816s | byte equality observed |
| mul_vs_test.test | 10 | 0.000799s | 0.000776s | 0.000814s | byte equality observed |
| neg_col_test.test | 10 | 0.000806s | 0.000783s | 0.000806s | byte equality observed |
| neg_row_test.test | 10 | 0.000802s | 0.000785s | 0.000814s | byte equality observed |
| normalize_q_test.test | 10 | 0.000800s | 0.000807s | 0.000816s | byte equality observed |
| normalize_v_test.test | 10 | 0.000814s | 0.000808s | 0.000793s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000805s | 0.000812s | 0.000791s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000783s | 0.000781s | 0.000797s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000799s | 0.000796s | 0.000809s | byte equality observed |
| plus_mm_test.test | 10 | 0.000796s | 0.000806s | 0.000822s | byte equality observed |
| plus_qq_test.test | 10 | 0.000787s | 0.000796s | 0.000812s | byte equality observed |
| plus_vv_test.test | 10 | 0.000794s | 0.000805s | 0.000832s | byte equality observed |
| projection_test.test | 10 | 0.000774s | 0.000786s | 0.000835s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000793s | 0.000812s | 0.000796s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000773s | 0.000774s | 0.000758s | byte equality observed |
| rot_mat_test.test | 1 | 0.022885s | 0.022550s | 0.026071s | byte equality observed |
| rot_quat_test.test | 10 | 0.000732s | 0.000734s | 0.000757s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000780s | 0.000740s | 0.000768s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000814s | 0.000816s | 0.000789s | byte equality observed |
| roty_mat_test.test | 10 | 0.000834s | 0.000838s | 0.000827s | byte equality observed |
| roty_quat_test.test | 10 | 0.000812s | 0.000820s | 0.000801s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000807s | 0.000840s | 0.000803s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000810s | 0.000839s | 0.000812s | byte equality observed |
| row_mat_test.test | 10 | 0.000804s | 0.000819s | 0.000802s | byte equality observed |
| row_test.test | 10 | 0.000800s | 0.000825s | 0.000857s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000805s | 0.000803s | 0.000814s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000804s | 0.000793s | 0.000819s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000800s | 0.000788s | 0.000793s | byte equality observed |
| slerp_test.test | 2 | 0.010857s | 0.009418s | 0.009922s | byte equality observed |
| swap_cols_test.test | 10 | 0.000739s | 0.000731s | 0.000741s | byte equality observed |
| swap_rows_test.test | 10 | 0.000739s | 0.000740s | 0.000727s | byte equality observed |
| swizzle2_test.test | 10 | 0.000798s | 0.000779s | 0.000793s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000791s | 0.000815s | 0.000836s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000801s | 0.000819s | 0.000835s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000798s | 0.000810s | 0.000828s | byte equality observed |
| swizzle3_test.test | 10 | 0.000791s | 0.000820s | 0.000837s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000812s | 0.000797s | 0.000841s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000812s | 0.000790s | 0.000800s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000794s | 0.000810s | 0.000794s | byte equality observed |
| swizzle4_test.test | 10 | 0.000797s | 0.000793s | 0.000793s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000828s | 0.000783s | 0.000799s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000829s | 0.000796s | 0.000772s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000832s | 0.000798s | 0.000800s | byte equality observed |
| to_string_test.test | 10 | 0.000854s | 0.000813s | 0.000822s | byte equality observed |
| transform_test.test | 10 | 0.000836s | 0.000796s | 0.000816s | byte equality observed |
| translation_mat_test.test | 10 | 0.000791s | 0.000767s | 0.000803s | byte equality observed |
| translation_test.test | 10 | 0.000803s | 0.000807s | 0.000837s | byte equality observed |
| transpose_test.test | 10 | 0.000797s | 0.000832s | 0.000798s | byte equality observed |
| vec_index_test.test | 10 | 0.000777s | 0.000832s | 0.000801s | byte equality observed |
| vec_register_test.test | 10 | 0.000806s | 0.000830s | 0.000833s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000799s | 0.000823s | 0.000802s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000813s | 0.000816s | 0.000834s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000829s | 0.000825s | 0.000848s | byte equality observed |
| zero_mat_test.test | 10 | 0.000821s | 0.000818s | 0.000824s | byte equality observed |
| zero_quat_test.test | 10 | 0.000816s | 0.000827s | 0.000795s | byte equality observed |
| zero_vec_test.test | 10 | 0.000810s | 0.000821s | 0.000813s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
