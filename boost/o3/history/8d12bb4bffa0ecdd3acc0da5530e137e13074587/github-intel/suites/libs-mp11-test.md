# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.030431 | 0.058980 | 0.092500 | — | — | — |
| complex_h.test | COMPILE | 0.127072 | 0.259670 | 0.348392 | — | — | — |
| mp_size.test | RUN | 0.146630 | 0.849911 | 0.484424 | 0.001189 | 0.001369 | 0.001229 |
| mp_size_2.test | RUN | 0.012540 | 0.029900 | 0.041890 | 0.000528 | 0.000537 | 0.001248 |
| mp_empty.test | RUN | 0.139043 | 0.532794 | 0.461146 | 0.001050 | 0.001248 | 0.001087 |
| mp_empty_2.test | RUN | 0.012233 | 0.030991 | 0.043161 | 0.000457 | 0.000563 | 0.001286 |
| mp_assign.test | RUN | 0.164910 | 1.122632 | 0.594604 | 0.001025 | 0.001176 | 0.001147 |
| mp_assign_2.test | RUN | 0.013034 | 0.030897 | 0.044689 | 0.000549 | 0.000552 | 0.001173 |
| mp_clear.test | RUN | 0.140805 | 0.477628 | 0.459351 | 0.001402 | 0.001353 | 0.001302 |
| mp_clear_2.test | RUN | 0.012850 | 0.029631 | 0.043358 | 0.000510 | 0.000483 | 0.001182 |
| mp_front.test | RUN | 0.145341 | 0.769266 | 0.526018 | 0.001220 | 0.001252 | 0.001091 |
| mp_front_2.test | RUN | 0.013580 | 0.030035 | 0.042284 | 0.000394 | 0.000539 | 0.001148 |
| mp_pop_front.test | RUN | 0.148852 | 0.811172 | 0.501070 | 0.001281 | 0.001201 | 0.001316 |
| mp_pop_front_2.test | RUN | 0.012393 | 0.029839 | 0.041443 | 0.000439 | 0.000466 | 0.001094 |
| mp_second.test | RUN | 0.149233 | 0.510075 | 0.479322 | 0.001363 | 0.001407 | 0.001250 |
| mp_second_2.test | RUN | 0.012800 | 0.030210 | 0.045409 | 0.000588 | 0.000583 | 0.001204 |
| mp_third.test | RUN | 0.133354 | 0.475904 | 0.453035 | 0.001214 | 0.001311 | 0.001292 |
| mp_third_2.test | RUN | 0.012320 | 0.030439 | 0.044291 | 0.000570 | 0.000500 | 0.001146 |
| mp_push_front.test | RUN | 0.191556 | 1.726538 | 0.833359 | 0.001300 | 0.001264 | 0.001220 |
| mp_push_front_2.test | RUN | 0.013494 | 0.029442 | 0.045212 | 0.000477 | 0.000531 | 0.001079 |
| mp_push_back.test | RUN | 0.190080 | 1.728803 | 0.847066 | 0.001261 | 0.001282 | 0.001374 |
| mp_push_back_2.test | RUN | 0.010630 | 0.030853 | 0.043861 | 0.000548 | 0.000541 | 0.001367 |
| mp_rename.test | RUN | 0.176454 | 1.597720 | 0.732454 | 0.001234 | 0.001220 | 0.001236 |
| mp_rename_2.test | RUN | 0.012780 | 0.030886 | 0.045213 | 0.000385 | 0.000519 | 0.001233 |
| mp_append.test | RUN | 0.186149 | 1.807900 | 0.799665 | 0.001274 | 0.001139 | 0.001326 |
| mp_append_2.test | RUN | 0.418256 | 4.068619 | 1.088150 | 0.001270 | 0.001207 | 0.000967 |
| mp_append_3.test | RUN | 0.012130 | 0.030310 | 0.044046 | 0.000683 | 0.000542 | 0.001212 |
| mp_append_sf.test | RUN | 0.135279 | 0.427441 | 0.431126 | 0.001318 | 0.001132 | 0.001376 |
| mp_replace_front.test | RUN | 0.169442 | 1.264383 | 0.647463 | 0.001342 | 0.001318 | 0.001436 |
| mp_replace_front_2.test | RUN | 0.012403 | 0.030761 | 0.046442 | 0.000547 | 0.000502 | 0.001340 |
| mp_replace_second.test | RUN | 0.161916 | 0.807484 | 0.599387 | 0.001274 | 0.001146 | 0.001306 |
| mp_replace_second_2.test | RUN | 0.013418 | 0.030397 | 0.045630 | 0.000498 | 0.000572 | 0.000968 |
| mp_replace_third.test | RUN | 0.151230 | 0.670404 | 0.553879 | 0.001239 | 0.001196 | 0.001434 |
| mp_replace_third_2.test | RUN | 0.012599 | 0.028806 | 0.046286 | 0.000529 | 0.000516 | 0.001319 |
| mp_apply_q.test | RUN | 0.173666 | 1.575699 | 0.731018 | 0.001414 | 0.001460 | 0.001143 |
| mp_apply_q_sf.test | RUN | 0.142293 | 0.441890 | 0.441645 | 0.001300 | 0.001346 | 0.001332 |
| mp_is_list.test | RUN | 0.141136 | 0.534903 | 0.459326 | 0.001172 | 0.001316 | 0.001305 |
| mp_list_c.test | RUN | 0.149827 | 0.646013 | 0.504279 | 0.001370 | 0.001388 | 0.001186 |
| mp_transform_front.test | RUN | 0.166057 | 1.276523 | 0.641615 | 0.001059 | 0.001245 | 0.001166 |
| mp_transform_front_2.test | RUN | 0.012831 | 0.029603 | 0.043778 | 0.000518 | 0.000460 | 0.001307 |
| mp_transform_second.test | RUN | 0.153348 | 1.092031 | 0.590586 | 0.001282 | 0.001195 | 0.001239 |
| mp_transform_second_2.test | RUN | 0.012474 | 0.029626 | 0.044698 | 0.000524 | 0.000568 | 0.001295 |
| mp_transform_third.test | RUN | 0.140991 | 0.841075 | 0.510595 | 0.001272 | 0.001280 | 0.001351 |
| mp_transform_third_2.test | RUN | 0.013184 | 0.027826 | 0.042255 | 0.000521 | 0.000442 | 0.001197 |
| mp_list_v.test | RUN | 0.011156 | 0.030234 | 0.042458 | 0.000548 | 0.000429 | 0.001121 |
| mp_rename_v.test | RUN | 0.012262 | 0.030218 | 0.043261 | 0.000496 | 0.000408 | 0.001100 |
| mp_is_value_list.test | RUN | 0.136694 | 0.329431 | 0.425767 | 0.001447 | 0.001282 | 0.001141 |
| mp_transform.test | RUN | 0.333431 | 2.721025 | 1.354045 | 0.001527 | 0.001351 | 0.001142 |
| mp_transform_2.test | RUN | 0.130037 | 0.290133 | 0.388827 | 0.001274 | 0.001348 | 0.001139 |
| mp_transform_q.test | RUN | 0.327585 | 2.601812 | 1.313157 | 0.001202 | 0.001487 | 0.001306 |
| mp_transform_q_2.test | RUN | 0.341974 | 0.821578 | 1.671596 | 0.001363 | 0.001351 | 0.001248 |
| mp_transform_sf.test | RUN | 0.148723 | 0.452630 | 0.467362 | 0.001210 | 0.001215 | 0.001311 |
| mp_transform_if.test | RUN | 0.181398 | 1.298270 | 0.697043 | 0.001279 | 0.001170 | 0.001205 |
| mp_transform_if_q.test | RUN | 0.183040 | 1.297541 | 0.712352 | 0.001210 | 0.001328 | 0.001047 |
| mp_filter.test | RUN | 0.160695 | 0.754203 | 0.523116 | 0.001255 | 0.001383 | 0.001004 |
| mp_fill.test | RUN | 0.152898 | 0.573327 | 0.496150 | 0.001250 | 0.001384 | 0.001194 |
| mp_fill_2.test | RUN | 0.023221 | 0.049250 | 0.072662 | 0.000592 | 0.000574 | 0.001254 |
| mp_count.test | RUN | 0.301431 | 1.394719 | 0.770453 | 0.001264 | 0.001115 | 0.001211 |
| mp_count_if.test | RUN | 0.309500 | 1.404782 | 0.847181 | 0.001204 | 0.001252 | 0.001195 |
| mp_count_if_q.test | RUN | 0.152338 | 0.913091 | 0.514210 | 0.001138 | 0.001285 | 0.001271 |
| mp_contains.test | RUN | 0.144091 | 0.541931 | 0.480712 | 0.001389 | 0.001253 | 0.001292 |
| mp_starts_with.test | RUN | 0.148104 | 0.545716 | 0.479070 | 0.001179 | 0.001458 | 0.001300 |
| mp_starts_with_sf.test | RUN | 0.141707 | 0.458763 | 0.456593 | 0.001217 | 0.001346 | 0.001166 |
| mp_repeat.test | RUN | 0.215719 | 2.282502 | 0.896406 | 0.001335 | 0.001196 | 0.001232 |
| mp_repeat_2.test | RUN | 0.022774 | 0.046855 | 0.073088 | 0.000564 | 0.000505 | 0.001167 |
| mp_repeat_3.test | RUN | 0.187602 | 0.294412 | 0.438868 | 0.001230 | 0.001233 | 0.001190 |
| mp_product.test | RUN | 0.169098 | 1.384207 | 0.663916 | 0.001190 | 0.001276 | 0.001144 |
| mp_drop.test | RUN | 0.186579 | 1.733407 | 0.726721 | 0.001191 | 0.001238 | 0.001177 |
| mp_drop_2.test | RUN | 0.022572 | 0.046864 | 0.074475 | 0.000478 | 0.000505 | 0.001177 |
| mp_iota.test | RUN | 0.175713 | 1.450673 | 0.659074 | 0.001362 | 0.001223 | 0.001087 |
| mp_iota_2.test | RUN | 0.191108 | 1.762136 | 0.768505 | 0.001197 | 0.001290 | 0.001281 |
| mp_at.test | RUN | 0.155394 | 0.754756 | 0.540075 | 0.001288 | 0.001177 | 0.001175 |
| mp_at_2.test | RUN | 0.022557 | 0.047015 | 0.074044 | 0.000510 | 0.000490 | 0.001161 |
| mp_at_sf.test | RUN | 0.146369 | 0.457174 | 0.453984 | 0.001194 | 0.001272 | 0.001094 |
| mp_take.test | RUN | 0.250946 | 2.275344 | 0.903080 | 0.001267 | 0.001315 | 0.001147 |
| mp_take_2.test | RUN | 0.022802 | 0.045800 | 0.070938 | 0.000614 | 0.000483 | 0.001252 |
| mp_slice.test | RUN | 0.289710 | 2.296700 | 1.168097 | 0.001311 | 0.001345 | 0.001223 |
| mp_slice_2.test | RUN | 0.022582 | 0.046202 | 0.074721 | 0.000519 | 0.000540 | 0.001170 |
| mp_replace.test | RUN | 0.183135 | 1.166414 | 0.732386 | 0.001282 | 0.001335 | 0.001184 |
| mp_replace_if.test | RUN | 0.175442 | 1.018746 | 0.670362 | 0.001297 | 0.001238 | 0.001344 |
| mp_replace_if_q.test | RUN | 0.170306 | 1.017202 | 0.680682 | 0.001114 | 0.001245 | 0.001221 |
| mp_copy_if.test | RUN | 0.178621 | 1.436725 | 0.636772 | 0.001253 | 0.001444 | 0.001229 |
| mp_copy_if_q.test | RUN | 0.177716 | 1.441564 | 0.641004 | 0.001374 | 0.001254 | 0.001103 |
| mp_remove.test | RUN | 0.173683 | 0.967843 | 0.670960 | 0.001362 | 0.001317 | 0.001147 |
| mp_remove_if.test | RUN | 0.178153 | 1.517964 | 0.675553 | 0.001107 | 0.001263 | 0.001242 |
| mp_remove_if_q.test | RUN | 0.180703 | 1.518621 | 0.693966 | 0.001226 | 0.001204 | 0.001151 |
| mp_partition.test | RUN | 0.182452 | 1.433594 | 0.737511 | 0.001270 | 0.001360 | 0.001138 |
| mp_partition_q.test | RUN | 0.180248 | 1.437440 | 0.749540 | 0.001248 | 0.001214 | 0.001229 |
| mp_sort.test | RUN | 0.169577 | 1.016720 | 0.645207 | 0.001281 | 0.001208 | 0.001252 |
| mp_sort_q.test | RUN | 0.171422 | 1.012328 | 0.645228 | 0.001233 | 0.001307 | 0.001178 |
| mp_find.test | RUN | 0.163733 | 1.097677 | 0.551561 | 0.001421 | 0.001226 | 0.001134 |
| mp_find_if.test | RUN | 0.163594 | 1.003403 | 0.525158 | 0.001362 | 0.001138 | 0.001208 |
| mp_find_if_q.test | RUN | 0.172063 | 1.119230 | 0.643550 | 0.001104 | 0.001304 | 0.001176 |
| mp_reverse.test | RUN | 0.335329 | 3.044588 | 1.288977 | 0.001389 | 0.001369 | 0.001243 |
| mp_fold.test | RUN | 0.614973 | 2.376373 | 3.291301 | 0.001336 | 0.001364 | 0.001188 |
| mp_fold_q.test | RUN | 0.163553 | 1.010218 | 0.621808 | 0.000850 | 0.001299 | 0.001324 |
| mp_fold_q_sf.test | RUN | 0.144537 | 0.456968 | 0.469565 | 0.001326 | 0.001143 | 0.001310 |
| mp_reverse_fold.test | RUN | 0.292129 | 2.244778 | 0.920577 | 0.001357 | 0.001346 | 0.001382 |
| mp_reverse_fold_q.test | RUN | 0.169881 | 1.238023 | 0.655494 | 0.001154 | 0.001332 | 0.001355 |
| mp_unique.test | RUN | 0.166365 | 1.103836 | 0.655213 | 0.001376 | 0.001336 | 0.001271 |
| mp_unique_if.test | RUN | 0.297273 | 2.369502 | 1.033713 | 0.001296 | 0.001273 | 0.001265 |
| mp_unique_if_q.test | RUN | 0.266299 | 2.344530 | 0.845141 | 0.001193 | 0.001280 | 0.001290 |
| mp_all_of.test | RUN | 0.432473 | 1.274970 | 1.093855 | 0.001543 | 0.001214 | 0.001123 |
| mp_all_of_q.test | RUN | 0.144640 | 0.526303 | 0.466235 | 0.001476 | 0.001299 | 0.001204 |
| mp_any_of.test | RUN | 0.430971 | 1.315710 | 1.052218 | 0.001216 | 0.001184 | 0.001286 |
| mp_any_of_q.test | RUN | 0.145780 | 0.516686 | 0.484836 | 0.001380 | 0.001272 | 0.001316 |
| mp_none_of.test | RUN | 0.436098 | 1.302119 | 1.035442 | 0.001270 | 0.001315 | 0.001292 |
| mp_none_of_q.test | RUN | 0.144281 | 0.541713 | 0.483258 | 0.001319 | 0.001321 | 0.001295 |
| mp_replace_at.test | RUN | 0.180785 | 1.100831 | 0.732761 | 0.001324 | 0.001326 | 0.001477 |
| mp_replace_at_c.test | RUN | 0.181098 | 1.118187 | 0.731615 | 0.001181 | 0.001245 | 0.001232 |
| mp_for_each.test | RUN | 0.166875 | 0.727790 | 0.748659 | 0.001159 | 0.001248 | 0.001127 |
| mp_insert.test | RUN | 0.279770 | 2.321483 | 1.073700 | 0.001193 | 0.001192 | 0.001266 |
| mp_insert_2.test | RUN | 0.023188 | 0.048875 | 0.069349 | 0.000506 | 0.000455 | 0.001023 |
| mp_erase.test | RUN | 0.306954 | 2.415443 | 1.248052 | 0.001281 | 0.001410 | 0.001161 |
| mp_erase_2.test | RUN | 0.023118 | 0.047840 | 0.069691 | 0.000554 | 0.000520 | 0.001366 |
| mp_with_index.test | RUN | 0.393396 | 4.860930 | 2.667208 | 0.001768 | 0.001539 | 0.001505 |
| mp_with_index_cx.test | RUN | 0.002562 | 0.014783 | 0.022535 | 0.000547 | 0.000550 | 0.001079 |
| mp_from_sequence.test | RUN | 0.179112 | 1.282000 | 0.689261 | 0.001215 | 0.001383 | 0.001468 |
| mp_from_sequence_2.test | RUN | 0.190720 | 1.518583 | 0.767843 | 0.001231 | 0.001234 | 0.001264 |
| mp_from_sequence_3.test | RUN | 0.155926 | 0.660950 | 0.538543 | 0.001210 | 0.001409 | 0.001031 |
| mp_min_element.test | RUN | 0.153894 | 0.592928 | 0.499445 | 0.001401 | 0.001354 | 0.001150 |
| mp_min_element_2.test | RUN | 0.021923 | 0.048166 | 0.072351 | 0.000523 | 0.000559 | 0.001182 |
| mp_min_element_q.test | RUN | 0.153363 | 0.594782 | 0.495693 | 0.001485 | 0.001219 | 0.001201 |
| mp_min_element_q_2.test | RUN | 0.022497 | 0.046132 | 0.070802 | 0.000518 | 0.000486 | 0.001263 |
| mp_max_element.test | RUN | 0.151106 | 0.594296 | 0.484639 | 0.001226 | 0.001304 | 0.001323 |
| mp_max_element_2.test | RUN | 0.022548 | 0.046776 | 0.072654 | 0.000435 | 0.000470 | 0.001116 |
| mp_max_element_q.test | RUN | 0.153215 | 0.596263 | 0.483218 | 0.001259 | 0.001233 | 0.001256 |
| mp_max_element_q_2.test | RUN | 0.022381 | 0.046464 | 0.073644 | 0.000544 | 0.000500 | 0.001179 |
| mp_nth_element.test | RUN | 0.167025 | 0.836971 | 0.616441 | 0.001364 | 0.001374 | 0.001268 |
| mp_nth_element_q.test | RUN | 0.166237 | 0.847389 | 0.610460 | 0.001214 | 0.001359 | 0.001299 |
| mp_back.test | RUN | 0.166049 | 0.702761 | 0.565440 | 0.001252 | 0.001210 | 0.001221 |
| mp_back_2.test | RUN | 0.021882 | 0.046807 | 0.073819 | 0.000559 | 0.000570 | 0.001257 |
| mp_pop_back.test | RUN | 0.466794 | 4.684083 | 1.237538 | 0.001335 | 0.001475 | 0.001212 |
| mp_pop_back_2.test | RUN | 0.022905 | 0.047712 | 0.071493 | 0.000574 | 0.000527 | 0.001207 |
| mp_flatten.test | RUN | 0.194613 | 1.646945 | 0.821126 | 0.001404 | 0.001265 | 0.001242 |
| mp_rotate_left.test | RUN | 0.192088 | 1.768734 | 0.807721 | 0.001496 | 0.001316 | 0.001271 |
| mp_rotate_right.test | RUN | 0.196522 | 1.774737 | 0.819595 | 0.001289 | 0.001240 | 0.001118 |
| mp_power_set.test | RUN | 0.195433 | 1.699249 | 0.818187 | 0.001498 | 0.001317 | 0.001157 |
| mp_partial_sum.test | RUN | 0.257023 | 2.282646 | 0.921576 | 0.001258 | 0.001280 | 0.001285 |
| mp_iterate.test | RUN | 0.166757 | 0.673844 | 0.634518 | 0.001227 | 0.001312 | 0.001195 |
| mp_pairwise_fold.test | RUN | 0.193002 | 1.573258 | 0.834185 | 0.001227 | 0.001393 | 0.001224 |
| mp_pairwise_fold_q.test | RUN | 0.152808 | 0.449388 | 0.468050 | 0.001343 | 0.001348 | 0.001306 |
| mp_sliding_fold.test | RUN | 0.378302 | 3.041788 | 1.535308 | 0.001347 | 0.001168 | 0.000925 |
| mp_sliding_fold_q.test | RUN | 0.372264 | 3.046969 | 1.562332 | 0.001069 | 0.001322 | 0.001276 |
| mp_intersperse.test | RUN | 0.178725 | 1.131251 | 0.710528 | 0.001237 | 0.001468 | 0.001253 |
| mp_split.test | RUN | 0.261256 | 2.191436 | 1.001676 | 0.001181 | 0.001384 | 0.001187 |
| mp_join.test | RUN | 0.203934 | 1.835832 | 0.906894 | 0.001262 | 0.001270 | 0.001257 |
| integral.test | RUN | 0.149372 | 0.808907 | 0.541249 | 0.001351 | 0.001389 | 0.001351 |
| mp_value.test | RUN | 0.009397 | 0.026281 | 0.038450 | 0.000516 | 0.000535 | 0.001181 |
| mp_identity.test | RUN | 0.149563 | 0.735116 | 0.503638 | 0.001217 | 0.001186 | 0.001379 |
| mp_inherit.test | RUN | 0.140386 | 0.516265 | 0.481666 | 0.001279 | 0.001330 | 0.001308 |
| mp_if.test | RUN | 0.143368 | 0.597421 | 0.470368 | 0.001531 | 0.001341 | 0.001274 |
| mp_if_sf.test | RUN | 0.136537 | 0.438082 | 0.424001 | 0.001212 | 0.001255 | 0.001308 |
| mp_eval_if.test | RUN | 0.145604 | 0.635752 | 0.501940 | 0.001446 | 0.001165 | 0.001302 |
| mp_eval_if_sf.test | RUN | 0.135296 | 0.446833 | 0.444516 | 0.001226 | 0.001184 | 0.001438 |
| mp_valid.test | RUN | 0.137116 | 0.452110 | 0.448418 | 0.001337 | 0.001320 | 0.001316 |
| mp_defer.test | RUN | 0.147733 | 0.775354 | 0.545634 | 0.001218 | 0.001475 | 0.001226 |
| mp_quote.test | RUN | 0.152793 | 0.782588 | 0.535744 | 0.001406 | 0.001276 | 0.001332 |
| mp_invoke_q.test | RUN | 0.163078 | 1.032543 | 0.604653 | 0.001202 | 0.001255 | 0.001114 |
| mp_invoke_q_sf.test | RUN | 0.135186 | 0.441198 | 0.435597 | 0.001224 | 0.001359 | 0.001244 |
| mp_quote_trait.test | RUN | 0.150968 | 0.864386 | 0.532922 | 0.001180 | 0.001174 | 0.001332 |
| mp_cond.test | RUN | 0.138197 | 0.518052 | 0.455640 | 0.001408 | 0.001272 | 0.001273 |
| mp_cond_sf.test | RUN | 0.135948 | 0.445154 | 0.437255 | 0.001311 | 0.001282 | 0.001088 |
| mp_not_fn.test | RUN | 0.135113 | 0.446622 | 0.429672 | 0.001342 | 0.001383 | 0.001175 |
| mp_eval_if_not.test | RUN | 0.143120 | 0.644207 | 0.487369 | 0.001201 | 0.001369 | 0.001262 |
| mp_eval_or.test | RUN | 0.137589 | 0.336703 | 0.446462 | 0.001420 | 0.001409 | 0.001167 |
| mp_compose.test | RUN | 0.153392 | 1.073099 | 0.587601 | 0.001213 | 0.001157 | 0.001293 |
| mp_valid_and_true.test | RUN | 0.137689 | 0.538570 | 0.452557 | 0.001310 | 0.001452 | 0.001183 |
| mp_compose_sf.test | COMPILE | 0.032143 | 0.060766 | 0.105979 | — | — | — |
| integer_sequence.test | RUN | 0.167351 | 1.045748 | 0.662914 | 0.001267 | 0.001249 | 0.001308 |
| tuple_for_each.test | RUN | 0.139106 | 0.378101 | 0.463105 | 0.001222 | 0.001028 | 0.001318 |
| tuple_for_each_cx.test | COMPILE | 0.026273 | 0.053164 | 0.081159 | — | — | — |
| tuple_apply.test | RUN | 0.140357 | 0.373220 | 0.473455 | 0.001190 | 0.001402 | 0.001196 |
| tuple_apply_cx.test | COMPILE | 0.037527 | 0.072895 | 0.110416 | — | — | — |
| construct_from_tuple.test | RUN | 0.144048 | 0.399466 | 0.462061 | 0.001392 | 0.001350 | 0.001326 |
| construct_from_tuple_cx.test | COMPILE | 0.038186 | 0.075229 | 0.106425 | — | — | — |
| tuple_transform.test | RUN | 0.234440 | 0.825459 | 0.926451 | 0.001267 | 0.001317 | 0.001146 |
| tuple_transform_2.test | RUN | 0.198524 | 0.595712 | 0.840836 | 0.001135 | 0.001220 | 0.001220 |
| tuple_transform_cx.test | COMPILE | 0.032766 | 0.071936 | 0.109644 | — | — | — |
| mp_set_contains.test | RUN | 0.147264 | 0.540185 | 0.475745 | 0.001230 | 0.001286 | 0.001440 |
| mp_set_push_back.test | RUN | 0.191062 | 1.709048 | 0.822692 | 0.001346 | 0.001389 | 0.001388 |
| mp_set_push_front.test | RUN | 0.250343 | 2.051061 | 0.946017 | 0.001407 | 0.001327 | 0.001150 |
| mp_is_set.test | RUN | 0.145589 | 0.545004 | 0.485864 | 0.001193 | 0.001405 | 0.001287 |
| mp_set_union.test | RUN | 0.179975 | 1.453180 | 0.781013 | 0.001202 | 0.001424 | 0.001187 |
| mp_set_union_sf.test | RUN | 0.139374 | 0.434166 | 0.451713 | 0.001267 | 0.001178 | 0.001233 |
| mp_set_difference.test | RUN | 0.170042 | 1.123798 | 0.657574 | 0.001198 | 0.001227 | 0.001236 |
| mp_set_difference_sf.test | RUN | 0.135548 | 0.434066 | 0.441077 | 0.001304 | 0.001349 | 0.001290 |
| mp_set_intersection.test | RUN | 0.164764 | 1.124233 | 0.647217 | 0.001225 | 0.001181 | 0.001201 |
| mp_set_intersection_sf.test | RUN | 0.141346 | 0.435289 | 0.439472 | 0.001183 | 0.001172 | 0.001306 |
| mp_all.test | RUN | 0.144412 | 0.535482 | 0.477194 | 0.001276 | 0.001371 | 0.001201 |
| mp_all_2.test | RUN | 0.438326 | 1.196888 | 1.083117 | 0.001202 | 0.001188 | 0.001264 |
| mp_and.test | RUN | 0.143994 | 0.541645 | 0.466179 | 0.001396 | 0.001336 | 0.001296 |
| mp_any.test | RUN | 0.141309 | 0.526306 | 0.486342 | 0.001365 | 0.001434 | 0.001262 |
| mp_any_2.test | RUN | 0.428672 | 1.174716 | 1.045737 | 0.001285 | 0.001270 | 0.001194 |
| mp_or.test | RUN | 0.140456 | 0.526062 | 0.461529 | 0.001364 | 0.001218 | 0.001346 |
| mp_same.test | RUN | 0.291001 | 0.896419 | 0.707572 | 0.001361 | 0.001156 | 0.001234 |
| mp_plus.test | RUN | 0.152861 | 0.634997 | 0.542736 | 0.001358 | 0.001220 | 0.001293 |
| mp_less.test | RUN | 0.142765 | 0.540623 | 0.477940 | 0.001329 | 0.001157 | 0.001302 |
| mp_min.test | RUN | 0.141232 | 0.486834 | 0.449387 | 0.001466 | 0.001287 | 0.001282 |
| mp_max.test | RUN | 0.145621 | 0.547660 | 0.472059 | 0.001234 | 0.001294 | 0.001186 |
| mp_similar.test | RUN | 0.142543 | 0.532791 | 0.475963 | 0.001381 | 0.001202 | 0.001257 |
| mp_map_find.test | RUN | 0.167866 | 0.988418 | 0.626067 | 0.001298 | 0.001155 | 0.001072 |
| mp_map_find_2.test | RUN | 0.155965 | 0.374551 | 0.528680 | 0.001256 | 0.001160 | 0.001216 |
| mp_map_find_3.test | RUN | 0.153055 | 0.375502 | 0.537663 | 0.001263 | 0.001193 | 0.001374 |
| mp_map_find_4.test | RUN | 0.146435 | 0.352134 | 0.493131 | 0.001217 | 0.001280 | 0.001178 |
| mp_map_contains.test | RUN | 0.152806 | 0.550923 | 0.490099 | 0.001426 | 0.001220 | 0.001464 |
| mp_map_insert.test | RUN | 0.199199 | 1.864381 | 0.901996 | 0.001628 | 0.001215 | 0.001340 |
| mp_map_replace.test | RUN | 0.268132 | 2.155208 | 1.046594 | 0.001198 | 0.001363 | 0.001374 |
| mp_map_erase.test | RUN | 0.192463 | 1.587760 | 0.857580 | 0.001183 | 0.001171 | 0.001253 |
| mp_map_update.test | RUN | 0.169410 | 1.023114 | 0.659278 | 0.001284 | 0.001307 | 0.001215 |
| mp_map_update_q.test | RUN | 0.168453 | 1.026245 | 0.661847 | 0.001504 | 0.001167 | 0.001133 |
| mp_map_keys.test | RUN | 0.165853 | 0.910439 | 0.644828 | 0.001217 | 0.001214 | 0.001311 |
| mp_is_map.test | RUN | 0.149115 | 0.549897 | 0.508163 | 0.001165 | 0.001269 | 0.001244 |
| mp_bind.test | RUN | 0.188413 | 1.674762 | 0.767891 | 0.001297 | 0.001125 | 0.001235 |
| mp_bind_q.test | RUN | 0.166858 | 1.030290 | 0.618399 | 0.001379 | 0.001321 | 0.001275 |
| mp_bind_front.test | RUN | 0.161881 | 1.135329 | 0.598053 | 0.001213 | 0.001191 | 0.001204 |
| mp_bind_back.test | RUN | 0.162257 | 1.128004 | 0.596628 | 0.001134 | 0.001255 | 0.001291 |
| mp_lambda.test | RUN | 0.386756 | 3.388030 | 1.626113 | 0.001241 | 0.000882 | 0.001073 |
| mpl.test | RUN | 0.325121 | 0.864401 | 1.279936 | 0.001331 | 0.001227 | 0.001201 |
| mpl_list.test | RUN | 0.180031 | 0.659652 | 0.585514 | 0.001129 | 0.001336 | 0.001251 |
| mpl_tuple.test | RUN | 0.177019 | 0.658861 | 0.595867 | 0.001231 | 0.001356 | 0.001166 |
| version.test | RUN | 0.087510 | 0.231442 | 0.301948 | 0.001505 | 0.001274 | 0.001317 |
| mp11_version.test | RUN | 0.111310 | 0.264193 | 0.355506 | 0.001212 | 0.001249 | 0.001220 |
| list_version.test | RUN | 0.094161 | 0.237657 | 0.300037 | 0.001129 | 0.001140 | 0.001202 |
| algorithm_version.test | RUN | 0.106742 | 0.253387 | 0.321815 | 0.001417 | 0.001268 | 0.001336 |
| integral_version.test | RUN | 0.093841 | 0.234109 | 0.291531 | 0.001234 | 0.001158 | 0.001169 |
| utility_version.test | RUN | 0.092238 | 0.232935 | 0.294236 | 0.001178 | 0.001175 | 0.001263 |
| function_version.test | RUN | 0.096021 | 0.238668 | 0.307267 | 0.001259 | 0.001214 | 0.001281 |
| map_version.test | RUN | 0.107146 | 0.252963 | 0.321570 | 0.001471 | 0.001193 | 0.001302 |
| set_version.test | RUN | 0.096171 | 0.242317 | 0.303153 | 0.001201 | 0.001153 | 0.001050 |
| bind_version.test | RUN | 0.107623 | 0.255285 | 0.322448 | 0.001180 | 0.001332 | 0.001126 |
| integer_sequence_version.test | RUN | 0.091419 | 0.230719 | 0.233932 | 0.001145 | 0.001162 | 0.000936 |
| tuple_version.test | RUN | 0.106107 | 0.255429 | 0.315560 | 0.000959 | 0.001163 | 0.000849 |
| mpl_version.test | RUN | 0.075130 | 0.175416 | 0.308753 | 0.000945 | 0.000877 | 0.000914 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.011×, 1.005× | 0.992× |
| clang | 1.102× | 1.105×, 1.099× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000733s | 0.000723s | 0.000731s | byte equality observed |
| bind_version.test | 10 | 0.000728s | 0.000734s | 0.000731s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000739s | 0.000743s | 0.000736s | byte equality observed |
| function_version.test | 10 | 0.000728s | 0.000744s | 0.000744s | byte equality observed |
| integer_sequence.test | 10 | 0.000724s | 0.000727s | 0.000737s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000721s | 0.000725s | 0.000732s | byte equality observed |
| integral.test | 10 | 0.000738s | 0.000709s | 0.000737s | byte equality observed |
| integral_version.test | 10 | 0.000737s | 0.000699s | 0.000739s | byte equality observed |
| list_version.test | 10 | 0.000732s | 0.000708s | 0.000740s | byte equality observed |
| map_version.test | 10 | 0.000730s | 0.000717s | 0.000764s | byte equality observed |
| mp11_version.test | 10 | 0.000729s | 0.000706s | 0.000757s | byte equality observed |
| mp_all.test | 10 | 0.000714s | 0.000726s | 0.000789s | byte equality observed |
| mp_all_2.test | 10 | 0.000731s | 0.000739s | 0.000825s | byte equality observed |
| mp_all_of.test | 10 | 0.000745s | 0.000732s | 0.000828s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000726s | 0.000727s | 0.000800s | byte equality observed |
| mp_and.test | 10 | 0.000720s | 0.000717s | 0.000828s | byte equality observed |
| mp_any.test | 10 | 0.000724s | 0.000744s | 0.000793s | byte equality observed |
| mp_any_2.test | 10 | 0.000730s | 0.000735s | 0.000803s | byte equality observed |
| mp_any_of.test | 10 | 0.000714s | 0.000743s | 0.000798s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000710s | 0.000744s | 0.000806s | byte equality observed |
| mp_append.test | 10 | 0.000733s | 0.000745s | 0.000805s | byte equality observed |
| mp_append_2.test | 10 | 0.000780s | 0.000747s | 0.000796s | byte equality observed |
| mp_append_3.test | 10 | 0.000368s | 0.000351s | 0.000788s | byte equality observed |
| mp_append_sf.test | 10 | 0.000786s | 0.000742s | 0.000791s | byte equality observed |
| mp_apply_q.test | 10 | 0.000793s | 0.000729s | 0.000801s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000784s | 0.000735s | 0.000794s | byte equality observed |
| mp_assign.test | 10 | 0.000801s | 0.000728s | 0.000817s | byte equality observed |
| mp_assign_2.test | 10 | 0.000368s | 0.000338s | 0.000799s | byte equality observed |
| mp_at.test | 10 | 0.000784s | 0.000755s | 0.000791s | byte equality observed |
| mp_at_2.test | 10 | 0.000374s | 0.000350s | 0.000790s | byte equality observed |
| mp_at_sf.test | 10 | 0.000782s | 0.000758s | 0.000795s | byte equality observed |
| mp_back.test | 10 | 0.000791s | 0.000745s | 0.000797s | byte equality observed |
| mp_back_2.test | 10 | 0.000372s | 0.000356s | 0.000767s | byte equality observed |
| mp_bind.test | 10 | 0.000787s | 0.000761s | 0.000786s | byte equality observed |
| mp_bind_back.test | 10 | 0.000801s | 0.000807s | 0.000781s | byte equality observed |
| mp_bind_front.test | 10 | 0.000786s | 0.000827s | 0.000789s | byte equality observed |
| mp_bind_q.test | 10 | 0.000807s | 0.000824s | 0.000790s | byte equality observed |
| mp_clear.test | 10 | 0.000807s | 0.000811s | 0.000793s | byte equality observed |
| mp_clear_2.test | 10 | 0.000370s | 0.000373s | 0.000802s | byte equality observed |
| mp_compose.test | 10 | 0.000776s | 0.000800s | 0.000771s | byte equality observed |
| mp_cond.test | 10 | 0.000776s | 0.000811s | 0.000801s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000776s | 0.000812s | 0.000815s | byte equality observed |
| mp_contains.test | 10 | 0.000798s | 0.000815s | 0.000821s | byte equality observed |
| mp_copy_if.test | 10 | 0.000799s | 0.000813s | 0.000804s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000789s | 0.000805s | 0.000788s | byte equality observed |
| mp_count.test | 10 | 0.000784s | 0.000789s | 0.000783s | byte equality observed |
| mp_count_if.test | 10 | 0.000784s | 0.000818s | 0.000776s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000780s | 0.000832s | 0.000806s | byte equality observed |
| mp_defer.test | 10 | 0.000787s | 0.000833s | 0.000792s | byte equality observed |
| mp_drop.test | 10 | 0.000790s | 0.000810s | 0.000787s | byte equality observed |
| mp_drop_2.test | 10 | 0.000369s | 0.000366s | 0.000807s | byte equality observed |
| mp_empty.test | 10 | 0.000808s | 0.000787s | 0.000794s | byte equality observed |
| mp_empty_2.test | 10 | 0.000365s | 0.000366s | 0.000792s | byte equality observed |
| mp_erase.test | 10 | 0.000792s | 0.000825s | 0.000793s | byte equality observed |
| mp_erase_2.test | 10 | 0.000365s | 0.000358s | 0.000762s | byte equality observed |
| mp_eval_if.test | 10 | 0.000814s | 0.000810s | 0.000791s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000777s | 0.000801s | 0.000790s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000795s | 0.000816s | 0.000794s | byte equality observed |
| mp_eval_or.test | 10 | 0.000800s | 0.000797s | 0.000810s | byte equality observed |
| mp_fill.test | 10 | 0.000785s | 0.000789s | 0.000798s | byte equality observed |
| mp_fill_2.test | 10 | 0.000370s | 0.000367s | 0.000808s | byte equality observed |
| mp_filter.test | 10 | 0.000771s | 0.000778s | 0.000837s | byte equality observed |
| mp_find.test | 10 | 0.000768s | 0.000796s | 0.000827s | byte equality observed |
| mp_find_if.test | 10 | 0.000779s | 0.000813s | 0.000814s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000820s | 0.000807s | 0.000781s | byte equality observed |
| mp_flatten.test | 10 | 0.000782s | 0.000801s | 0.000783s | byte equality observed |
| mp_fold.test | 10 | 0.000804s | 0.000798s | 0.000804s | byte equality observed |
| mp_fold_q.test | 10 | 0.000773s | 0.000798s | 0.000776s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000777s | 0.000766s | 0.000791s | byte equality observed |
| mp_for_each.test | 10 | 0.000781s | 0.000804s | 0.000800s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000780s | 0.000818s | 0.000808s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000810s | 0.000796s | 0.000809s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000793s | 0.000803s | 0.000831s | byte equality observed |
| mp_front.test | 10 | 0.000779s | 0.000786s | 0.000803s | byte equality observed |
| mp_front_2.test | 10 | 0.000369s | 0.000371s | 0.000787s | byte equality observed |
| mp_identity.test | 10 | 0.000777s | 0.000826s | 0.000779s | byte equality observed |
| mp_if.test | 10 | 0.000790s | 0.000796s | 0.000796s | byte equality observed |
| mp_if_sf.test | 10 | 0.000802s | 0.000810s | 0.000823s | byte equality observed |
| mp_inherit.test | 10 | 0.000803s | 0.000809s | 0.000830s | byte equality observed |
| mp_insert.test | 10 | 0.000810s | 0.000812s | 0.000816s | byte equality observed |
| mp_insert_2.test | 10 | 0.000364s | 0.000373s | 0.000780s | byte equality observed |
| mp_intersperse.test | 10 | 0.000811s | 0.000819s | 0.000785s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000798s | 0.000829s | 0.000806s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000783s | 0.000803s | 0.000820s | byte equality observed |
| mp_iota.test | 10 | 0.000775s | 0.000784s | 0.000808s | byte equality observed |
| mp_iota_2.test | 10 | 0.000795s | 0.000781s | 0.000824s | byte equality observed |
| mp_is_list.test | 10 | 0.000797s | 0.000801s | 0.000830s | byte equality observed |
| mp_is_map.test | 10 | 0.000797s | 0.000772s | 0.000792s | byte equality observed |
| mp_is_set.test | 10 | 0.000803s | 0.000790s | 0.000795s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000797s | 0.000762s | 0.000793s | byte equality observed |
| mp_iterate.test | 10 | 0.000774s | 0.000786s | 0.000764s | byte equality observed |
| mp_join.test | 10 | 0.000796s | 0.000818s | 0.000785s | byte equality observed |
| mp_lambda.test | 10 | 0.000810s | 0.000845s | 0.000775s | byte equality observed |
| mp_less.test | 10 | 0.000787s | 0.000814s | 0.000790s | byte equality observed |
| mp_list_c.test | 10 | 0.000788s | 0.000797s | 0.000782s | byte equality observed |
| mp_list_v.test | 10 | 0.000361s | 0.000363s | 0.000797s | byte equality observed |
| mp_map_contains.test | 10 | 0.000785s | 0.000784s | 0.000778s | byte equality observed |
| mp_map_erase.test | 10 | 0.000775s | 0.000797s | 0.000803s | byte equality observed |
| mp_map_find.test | 10 | 0.000788s | 0.000834s | 0.000812s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000786s | 0.000812s | 0.000801s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000800s | 0.000800s | 0.000810s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000806s | 0.000817s | 0.000834s | byte equality observed |
| mp_map_insert.test | 10 | 0.000780s | 0.000815s | 0.000825s | byte equality observed |
| mp_map_keys.test | 10 | 0.000797s | 0.000779s | 0.000823s | byte equality observed |
| mp_map_replace.test | 10 | 0.000806s | 0.000795s | 0.000807s | byte equality observed |
| mp_map_update.test | 10 | 0.000802s | 0.000822s | 0.000789s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000798s | 0.000819s | 0.000764s | byte equality observed |
| mp_max.test | 10 | 0.000782s | 0.000803s | 0.000794s | byte equality observed |
| mp_max_element.test | 10 | 0.000807s | 0.000783s | 0.000804s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000363s | 0.000375s | 0.000775s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000782s | 0.000795s | 0.000780s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000363s | 0.000369s | 0.000785s | byte equality observed |
| mp_min.test | 10 | 0.000790s | 0.000805s | 0.000793s | byte equality observed |
| mp_min_element.test | 10 | 0.000777s | 0.000783s | 0.000799s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000368s | 0.000369s | 0.000764s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000795s | 0.000787s | 0.000780s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000365s | 0.000374s | 0.000747s | byte equality observed |
| mp_none_of.test | 10 | 0.000788s | 0.000803s | 0.000798s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000788s | 0.000785s | 0.000795s | byte equality observed |
| mp_not_fn.test | 10 | 0.000795s | 0.000818s | 0.000812s | byte equality observed |
| mp_nth_element.test | 10 | 0.000796s | 0.000812s | 0.000813s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000797s | 0.000771s | 0.000782s | byte equality observed |
| mp_or.test | 10 | 0.000806s | 0.000815s | 0.000803s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000800s | 0.000824s | 0.000825s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000787s | 0.000829s | 0.000813s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000809s | 0.000822s | 0.000822s | byte equality observed |
| mp_partition.test | 10 | 0.000775s | 0.000790s | 0.000825s | byte equality observed |
| mp_partition_q.test | 10 | 0.000790s | 0.000803s | 0.000810s | byte equality observed |
| mp_plus.test | 10 | 0.000791s | 0.000823s | 0.000812s | byte equality observed |
| mp_pop_back.test | 10 | 0.000804s | 0.000805s | 0.000796s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000367s | 0.000365s | 0.000773s | byte equality observed |
| mp_pop_front.test | 10 | 0.000791s | 0.000780s | 0.000778s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000365s | 0.000374s | 0.000790s | byte equality observed |
| mp_power_set.test | 10 | 0.000777s | 0.000785s | 0.000790s | byte equality observed |
| mp_product.test | 10 | 0.000799s | 0.000771s | 0.000783s | byte equality observed |
| mp_push_back.test | 10 | 0.000773s | 0.000796s | 0.000799s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000369s | 0.000358s | 0.000807s | byte equality observed |
| mp_push_front.test | 10 | 0.000789s | 0.000790s | 0.000771s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000368s | 0.000365s | 0.000759s | byte equality observed |
| mp_quote.test | 10 | 0.000788s | 0.000795s | 0.000791s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000787s | 0.000825s | 0.000797s | byte equality observed |
| mp_remove.test | 10 | 0.000782s | 0.000822s | 0.000807s | byte equality observed |
| mp_remove_if.test | 10 | 0.000784s | 0.000819s | 0.000799s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000793s | 0.000809s | 0.000782s | byte equality observed |
| mp_rename.test | 10 | 0.000794s | 0.000819s | 0.000787s | byte equality observed |
| mp_rename_2.test | 10 | 0.000369s | 0.000358s | 0.000746s | byte equality observed |
| mp_rename_v.test | 10 | 0.000362s | 0.000370s | 0.000777s | byte equality observed |
| mp_repeat.test | 10 | 0.000794s | 0.000814s | 0.000788s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000367s | 0.000363s | 0.000778s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000779s | 0.000825s | 0.000784s | byte equality observed |
| mp_replace.test | 10 | 0.000787s | 0.000836s | 0.000803s | byte equality observed |
| mp_replace_at.test | 10 | 0.000809s | 0.000818s | 0.000842s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000819s | 0.000794s | 0.000821s | byte equality observed |
| mp_replace_front.test | 10 | 0.000787s | 0.000784s | 0.000776s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000369s | 0.000362s | 0.000746s | byte equality observed |
| mp_replace_if.test | 10 | 0.000791s | 0.000807s | 0.000778s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000791s | 0.000798s | 0.000780s | byte equality observed |
| mp_replace_second.test | 10 | 0.000786s | 0.000795s | 0.000804s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000365s | 0.000362s | 0.000763s | byte equality observed |
| mp_replace_third.test | 10 | 0.000781s | 0.000787s | 0.000771s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000366s | 0.000368s | 0.000774s | byte equality observed |
| mp_reverse.test | 10 | 0.000814s | 0.000800s | 0.000815s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000816s | 0.000789s | 0.000798s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000817s | 0.000803s | 0.000786s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000802s | 0.000798s | 0.000819s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000815s | 0.000810s | 0.000807s | byte equality observed |
| mp_same.test | 10 | 0.000812s | 0.000791s | 0.000814s | byte equality observed |
| mp_second.test | 10 | 0.000799s | 0.000794s | 0.000789s | byte equality observed |
| mp_second_2.test | 10 | 0.000365s | 0.000361s | 0.000802s | byte equality observed |
| mp_set_contains.test | 10 | 0.000777s | 0.000812s | 0.000792s | byte equality observed |
| mp_set_difference.test | 10 | 0.000819s | 0.000809s | 0.000795s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000809s | 0.000814s | 0.000783s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000781s | 0.000806s | 0.000779s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000795s | 0.000851s | 0.000822s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000776s | 0.000829s | 0.000824s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000811s | 0.000799s | 0.000828s | byte equality observed |
| mp_set_union.test | 10 | 0.000792s | 0.000801s | 0.000830s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000788s | 0.000792s | 0.000798s | byte equality observed |
| mp_similar.test | 10 | 0.000802s | 0.000813s | 0.000800s | byte equality observed |
| mp_size.test | 10 | 0.000790s | 0.000798s | 0.000797s | byte equality observed |
| mp_size_2.test | 10 | 0.000367s | 0.000366s | 0.000806s | byte equality observed |
| mp_slice.test | 10 | 0.000819s | 0.000799s | 0.000800s | byte equality observed |
| mp_slice_2.test | 10 | 0.000364s | 0.000365s | 0.000791s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000798s | 0.000821s | 0.000785s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000792s | 0.000787s | 0.000800s | byte equality observed |
| mp_sort.test | 10 | 0.000808s | 0.000779s | 0.000783s | byte equality observed |
| mp_sort_q.test | 10 | 0.000808s | 0.000794s | 0.000820s | byte equality observed |
| mp_split.test | 10 | 0.000798s | 0.000798s | 0.000812s | byte equality observed |
| mp_starts_with.test | 10 | 0.000782s | 0.000785s | 0.000823s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000793s | 0.000801s | 0.000804s | byte equality observed |
| mp_take.test | 10 | 0.000812s | 0.000824s | 0.000790s | byte equality observed |
| mp_take_2.test | 10 | 0.000369s | 0.000367s | 0.000816s | byte equality observed |
| mp_third.test | 10 | 0.000785s | 0.000813s | 0.000793s | byte equality observed |
| mp_third_2.test | 10 | 0.000365s | 0.000369s | 0.000783s | byte equality observed |
| mp_transform.test | 10 | 0.000803s | 0.000810s | 0.000783s | byte equality observed |
| mp_transform_2.test | 10 | 0.000767s | 0.000769s | 0.000764s | byte equality observed |
| mp_transform_front.test | 10 | 0.000785s | 0.000806s | 0.000791s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000360s | 0.000367s | 0.000787s | byte equality observed |
| mp_transform_if.test | 10 | 0.000792s | 0.000813s | 0.000774s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000780s | 0.000811s | 0.000789s | byte equality observed |
| mp_transform_q.test | 10 | 0.000795s | 0.000793s | 0.000795s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000800s | 0.000816s | 0.000796s | byte equality observed |
| mp_transform_second.test | 10 | 0.000778s | 0.000786s | 0.000822s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000370s | 0.000371s | 0.000819s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000802s | 0.000788s | 0.000792s | byte equality observed |
| mp_transform_third.test | 10 | 0.000779s | 0.000807s | 0.000794s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000366s | 0.000366s | 0.000787s | byte equality observed |
| mp_unique.test | 10 | 0.000779s | 0.000808s | 0.000793s | byte equality observed |
| mp_unique_if.test | 10 | 0.000806s | 0.000792s | 0.000798s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000786s | 0.000787s | 0.000788s | byte equality observed |
| mp_valid.test | 10 | 0.000795s | 0.000839s | 0.000801s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000782s | 0.000818s | 0.000795s | byte equality observed |
| mp_value.test | 10 | 0.000369s | 0.000369s | 0.000791s | byte equality observed |
| mp_with_index.test | 10 | 0.001108s | 0.001060s | 0.001004s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000360s | 0.000373s | 0.000762s | byte equality observed |
| mpl.test | 10 | 0.000831s | 0.000781s | 0.000769s | byte equality observed |
| mpl_list.test | 10 | 0.000783s | 0.000790s | 0.000783s | byte equality observed |
| mpl_tuple.test | 10 | 0.000787s | 0.000831s | 0.000788s | byte equality observed |
| mpl_version.test | 10 | 0.000787s | 0.000814s | 0.000765s | byte equality observed |
| set_version.test | 10 | 0.000791s | 0.000795s | 0.000790s | byte equality observed |
| tuple_apply.test | 10 | 0.000802s | 0.000843s | 0.000798s | byte equality observed |
| tuple_for_each.test | 10 | 0.000797s | 0.000794s | 0.000796s | byte equality observed |
| tuple_transform.test | 10 | 0.000781s | 0.000811s | 0.000817s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000816s | 0.000835s | 0.000813s | byte equality observed |
| tuple_version.test | 10 | 0.000812s | 0.000798s | 0.000839s | byte equality observed |
| utility_version.test | 10 | 0.000778s | 0.000792s | 0.000820s | byte equality observed |
| version.test | 10 | 0.000804s | 0.000789s | 0.000840s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
