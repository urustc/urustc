# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.545839 | 3.501554 | 2.961394 | 0.002209 | 0.001821 | 0.002032 |
| any_completion_executor_select.test | RUN | 0.542349 | 3.501150 | 3.104396 | 0.002242 | 0.001739 | 0.001822 |
| any_completion_handler.test | RUN | 0.633401 | 3.238827 | 2.686264 | 0.001370 | 0.001546 | 0.001375 |
| any_completion_handler_select.test | RUN | 0.637895 | 3.319627 | 2.873364 | 0.001574 | 0.001632 | 0.001342 |
| any_io_executor.test | RUN | 0.579237 | 3.760489 | 3.163509 | 0.001401 | 0.001814 | 0.001850 |
| any_io_executor_select.test | RUN | 0.592335 | 3.699855 | 3.294772 | 0.001692 | 0.002172 | 0.001796 |
| append.test | RUN | 0.531652 | 3.012680 | 2.386013 | 0.001415 | 0.001869 | 0.001274 |
| append_select.test | RUN | 0.542721 | 3.095231 | 2.413703 | 0.001329 | 0.001645 | 0.001086 |
| as_tuple.test | RUN | 0.691104 | 3.684811 | 3.403872 | 0.001720 | 0.001560 | 0.001438 |
| as_tuple_select.test | RUN | 0.704736 | 3.619389 | 3.349211 | 0.001426 | 0.001491 | 0.001238 |
| associated_allocator.test | LINK | 0.134787 | 0.297922 | 0.355012 | — | — | — |
| associated_allocator_select.test | LINK | 0.135544 | 0.295407 | 0.362786 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.152766 | 0.319759 | 0.381480 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.152545 | 0.323581 | 0.413484 | — | — | — |
| associated_executor.test | LINK | 0.221050 | 0.559037 | 0.638475 | — | — | — |
| associated_executor_select.test | LINK | 0.221324 | 0.559155 | 0.649023 | — | — | — |
| associated_immediate_executor.test | LINK | 0.204480 | 0.518679 | 0.607668 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.203772 | 0.520241 | 0.573907 | — | — | — |
| associator.test | LINK | 0.115099 | 0.241192 | 0.297867 | — | — | — |
| associator_select.test | LINK | 0.111807 | 0.245245 | 0.297254 | — | — | — |
| awaitable.test | LINK | 0.113566 | 0.245404 | 0.293553 | — | — | — |
| awaitable_select.test | LINK | 0.114243 | 0.249486 | 0.282239 | — | — | — |
| basic_datagram_socket.test | LINK | 0.346963 | 0.781381 | 1.127196 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.352177 | 0.799196 | 1.129940 | — | — | — |
| basic_deadline_timer.test | LINK | 0.414090 | 0.930437 | 1.283082 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.418396 | 0.945398 | 1.302525 | — | — | — |
| basic_file.test | LINK | 0.111136 | 0.243677 | 0.293032 | — | — | — |
| basic_file_select.test | LINK | 0.112690 | 0.244886 | 0.296143 | — | — | — |
| basic_random_access_file.test | LINK | 0.113491 | 0.247940 | 0.298423 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.111715 | 0.246070 | 0.294267 | — | — | — |
| basic_raw_socket.test | LINK | 0.351183 | 0.790548 | 1.122682 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.363134 | 0.805570 | 1.152594 | — | — | — |
| basic_readable_pipe.test | LINK | 0.347342 | 0.751338 | 0.980314 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.357638 | 0.797140 | 1.186231 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.354387 | 0.785508 | 1.120007 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.362445 | 0.802276 | 1.145594 | — | — | — |
| basic_signal_set.test | LINK | 0.323198 | 0.718575 | 0.877782 | — | — | — |
| basic_signal_set_select.test | LINK | 0.348341 | 0.775121 | 1.103500 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.351967 | 0.790363 | 1.121091 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.364134 | 0.805961 | 1.146443 | — | — | — |
| basic_stream_file.test | LINK | 0.113462 | 0.243818 | 0.299855 | — | — | — |
| basic_stream_file_select.test | LINK | 0.113273 | 0.245780 | 0.292639 | — | — | — |
| basic_stream_socket.test | LINK | 0.351690 | 0.785083 | 1.116213 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.363775 | 0.798872 | 1.131967 | — | — | — |
| basic_streambuf.test | LINK | 0.169943 | 0.354947 | 0.425662 | — | — | — |
| basic_streambuf_select.test | LINK | 0.170575 | 0.354666 | 0.424216 | — | — | — |
| basic_waitable_timer.test | LINK | 0.331821 | 0.742873 | 1.041342 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.333355 | 0.758589 | 1.059471 | — | — | — |
| basic_writable_pipe.test | LINK | 0.337962 | 0.744117 | 0.965867 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.347936 | 0.799732 | 1.165289 | — | — | — |
| bind_allocator.test | RUN | 0.576370 | 3.061973 | 2.643616 | 0.002080 | 0.001858 | 0.001436 |
| bind_allocator_select.test | RUN | 0.588173 | 3.083652 | 2.596241 | 0.001871 | 0.001431 | 0.001516 |
| bind_cancellation_slot.test | RUN | 0.588468 | 3.074825 | 2.650750 | 0.001496 | 0.001075 | 0.000860 |
| bind_cancellation_slot_select.test | RUN | 0.602302 | 3.117566 | 2.555190 | 0.001089 | 0.001113 | 0.000955 |
| bind_executor.test | RUN | 0.404779 | 2.109822 | 1.666645 | 0.001752 | 0.001796 | 0.001545 |
| bind_executor_select.test | RUN | 0.408269 | 2.142008 | 1.647323 | 0.001631 | 0.001666 | 0.001341 |
| bind_immediate_executor.test | RUN | 0.291908 | 1.738648 | 1.055380 | 0.000994 | 0.001062 | 0.000926 |
| bind_immediate_executor_select.test | RUN | 0.303729 | 1.691003 | 1.148607 | 0.000993 | 0.000982 | 0.000878 |
| buffer.test | RUN | 0.175006 | 0.716865 | 0.616431 | 0.000960 | 0.000942 | 0.000845 |
| buffer_select.test | RUN | 0.178182 | 0.712904 | 0.605151 | 0.000950 | 0.001029 | 0.000840 |
| buffer_registration.test | LINK | 0.139389 | 0.352376 | 0.356304 | — | — | — |
| buffer_registration_select.test | LINK | 0.141088 | 0.352189 | 0.356769 | — | — | — |
| buffered_read_stream.test | RUN | 0.667047 | 4.746129 | 3.649199 | 0.001318 | 0.001776 | 0.001480 |
| buffered_read_stream_select.test | RUN | 0.677813 | 4.749412 | 3.519279 | 0.001233 | 0.001474 | 0.001774 |
| buffered_stream.test | RUN | 0.938816 | 7.441307 | 6.431641 | 0.001856 | 0.001653 | 0.001558 |
| buffered_stream_select.test | RUN | 0.984624 | 7.570629 | 6.210254 | 0.001958 | 0.001840 | 0.001504 |
| buffered_write_stream.test | RUN | 1.117997 | 6.426251 | 5.554030 | 0.001810 | 0.001959 | 0.001737 |
| buffered_write_stream_select.test | RUN | 1.134170 | 6.475436 | 5.314849 | 0.001898 | 0.001610 | 0.001729 |
| buffers_iterator.test | RUN | 0.320117 | 0.572666 | 0.879660 | 0.001308 | 0.001399 | 0.001266 |
| buffers_iterator_select.test | RUN | 0.315064 | 0.566386 | 0.873310 | 0.001334 | 0.001618 | 0.001072 |
| cancel_after.test | RUN | 0.927638 | 5.032794 | 4.108765 | 0.003892 | 0.003738 | 0.003352 |
| cancel_after_select.test | RUN | 0.941685 | 4.978241 | 4.072313 | 0.004342 | 0.004069 | 0.002773 |
| cancel_at.test | RUN | 0.847402 | 4.478040 | 4.020411 | 0.003684 | 0.003477 | 0.002914 |
| cancel_at_select.test | RUN | 0.809726 | 4.440762 | 3.975247 | 0.003566 | 0.003458 | 0.002902 |
| cancellation_signal.test | LINK | 0.099562 | 0.210578 | 0.267535 | — | — | — |
| cancellation_signal_select.test | LINK | 0.097958 | 0.206989 | 0.349119 | — | — | — |
| cancellation_state.test | LINK | 0.107911 | 0.207375 | 0.379877 | — | — | — |
| cancellation_state_select.test | LINK | 0.146037 | 0.205492 | 0.374539 | — | — | — |
| cancellation_type.test | LINK | 0.110196 | 0.161473 | 0.296493 | — | — | — |
| cancellation_type_select.test | LINK | 0.110199 | 0.160424 | 0.302315 | — | — | — |
| co_composed.test | RUN | 0.115220 | 0.159733 | 0.298362 | 0.001469 | 0.001010 | 0.001322 |
| co_composed_select.test | RUN | 0.110370 | 0.162553 | 0.295933 | 0.001460 | 0.001278 | 0.001378 |
| co_spawn.test | LINK | 0.113841 | 0.196454 | 0.293652 | — | — | — |
| co_spawn_select.test | LINK | 0.110833 | 0.246807 | 0.298223 | — | — | — |
| completion_condition.test | LINK | 0.138925 | 0.378710 | 0.390722 | — | — | — |
| completion_condition_select.test | LINK | 0.144862 | 0.384772 | 0.403928 | — | — | — |
| compose.test | RUN | 0.708040 | 3.810250 | 3.423205 | 0.002067 | 0.001756 | 0.001797 |
| compose_select.test | RUN | 0.721355 | 3.777814 | 3.355487 | 0.001835 | 0.001528 | 0.001871 |
| composed.test | RUN | 0.698560 | 3.779044 | 3.323881 | 0.001626 | 0.001427 | 0.001536 |
| composed_select.test | RUN | 0.668210 | 3.713883 | 3.289665 | 0.001590 | 0.001526 | 0.001540 |
| config.test | RUN | 0.340416 | 2.413416 | 1.427315 | 0.001459 | 0.001552 | 0.001240 |
| config_select.test | RUN | 0.370199 | 2.567414 | 1.669202 | 0.001339 | 0.001568 | 0.001297 |
| connect.test | LINK | 1.125368 | 8.116539 | 6.984375 | — | — | — |
| connect_select.test | LINK | 1.138038 | 8.037744 | 7.065640 | — | — | — |
| connect_pipe.test | RUN | 0.608413 | 3.037781 | 2.615310 | 0.001458 | 0.001717 | 0.001267 |
| connect_pipe_select.test | RUN | 0.624569 | 3.179505 | 2.783623 | 0.001445 | 0.001429 | 0.001259 |
| consign.test | RUN | 0.529163 | 2.993670 | 2.434502 | 0.001659 | 0.001396 | 0.001467 |
| consign_select.test | RUN | 0.539911 | 3.068029 | 2.438724 | 0.001381 | 0.001320 | 0.001122 |
| coroutine.test | LINK | 0.115378 | 0.282279 | 0.337523 | — | — | — |
| coroutine_select.test | LINK | 0.119186 | 0.286741 | 0.323701 | — | — | — |
| deadline_timer.test | RUN | 0.784588 | 3.865761 | 3.384017 | 0.002835 | 0.002394 | 0.002931 |
| deadline_timer_select.test | RUN | 0.783212 | 3.790348 | 3.362814 | 0.002406 | 0.003203 | 0.002745 |
| deferred.test | RUN | 0.121185 | 0.269028 | 0.316432 | 0.001300 | 0.001275 | 0.001383 |
| deferred_select.test | RUN | 0.124031 | 0.263065 | 0.317151 | 0.001274 | 0.001259 | 0.001192 |
| detached.test | LINK | 0.142519 | 0.290522 | 0.356244 | — | — | — |
| detached_select.test | LINK | 0.137102 | 0.289373 | 0.357533 | — | — | — |
| disposition.test | RUN | 0.144139 | 0.707722 | 0.666590 | 0.001009 | 0.001459 | 0.001248 |
| disposition_select.test | RUN | 0.132228 | 0.710622 | 0.663782 | 0.000965 | 0.001576 | 0.001413 |
| error.test | RUN | 0.120609 | 0.686872 | 0.584808 | 0.000980 | 0.001487 | 0.001235 |
| error_select.test | RUN | 0.118736 | 0.689374 | 0.579737 | 0.000974 | 0.001282 | 0.001337 |
| file_base.test | LINK | 0.148572 | 0.558823 | 0.639628 | — | — | — |
| file_base_select.test | LINK | 0.149702 | 0.549771 | 0.592526 | — | — | — |
| fwd_first.test | LINK | 0.345801 | 0.942264 | 1.155651 | — | — | — |
| fwd_last.test | LINK | 0.348995 | 0.803153 | 1.158306 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.132285 | 0.322932 | 0.408816 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.132640 | 0.328833 | 0.409421 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.572350 | 3.070353 | 2.436530 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.568413 | 3.156250 | 2.407480 | — | — | — |
| generic_raw_protocol.test | LINK | 0.561149 | 3.039495 | 2.418233 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.558849 | 3.148143 | 2.395466 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.484911 | 2.578090 | 2.079486 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.488612 | 2.605554 | 2.064183 | — | — | — |
| generic_stream_protocol.test | LINK | 0.518594 | 2.754303 | 2.226608 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.517810 | 2.801715 | 2.219483 | — | — | — |
| high_resolution_timer.test | LINK | 0.222279 | 0.480006 | 0.638833 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.222173 | 0.493661 | 0.652330 | — | — | — |
| immediate.test | LINK | 0.148956 | 0.371106 | 0.397860 | — | — | — |
| immediate_select.test | LINK | 0.148936 | 0.367413 | 0.393686 | — | — | — |
| inline_executor.test | RUN | 0.187349 | 0.579765 | 0.605595 | 0.001007 | 0.000996 | 0.000902 |
| inline_executor_select.test | RUN | 0.187347 | 0.580914 | 0.600960 | 0.000940 | 0.000960 | 0.000870 |
| inline_or_executor.test | RUN | 0.303213 | 1.771860 | 1.193847 | 0.000978 | 0.001008 | 0.000982 |
| inline_or_executor_select.test | RUN | 0.313542 | 1.812350 | 1.293465 | 0.000945 | 0.000976 | 0.000909 |
| io_context.test | RUN | 0.446859 | 2.729307 | 2.109122 | 0.001938 | 0.002035 | 0.001906 |
| io_context_select.test | RUN | 0.448969 | 2.685889 | 2.099145 | 0.001630 | 0.001962 | 0.001816 |
| io_context_strand.test | RUN | 0.425185 | 2.328374 | 1.846876 | 0.001855 | 0.001887 | 0.001983 |
| io_context_strand_select.test | RUN | 0.433148 | 2.287993 | 1.856326 | 0.001646 | 0.001805 | 0.001653 |
| ip_address.test | LINK | 0.152180 | 0.525797 | 0.515586 | — | — | — |
| ip_address_select.test | LINK | 0.149723 | 0.521653 | 0.534199 | — | — | — |
| ip_address_v4.test | LINK | 0.155048 | 0.557412 | 0.894953 | — | — | — |
| ip_address_v4_select.test | LINK | 0.155049 | 0.556613 | 0.932900 | — | — | — |
| ip_address_v6.test | LINK | 0.178972 | 0.726472 | 1.149478 | — | — | — |
| ip_address_v6_select.test | LINK | 0.178991 | 0.726557 | 1.094964 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.136138 | 0.346232 | 0.711261 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.136386 | 0.346540 | 0.707178 | — | — | — |
| ip_basic_resolver.test | LINK | 0.223806 | 0.500131 | 1.069842 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.228489 | 0.514021 | 1.103870 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.075093 | 0.168464 | 0.297418 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.074591 | 0.184266 | 0.297193 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.135049 | 0.490826 | 0.692419 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.135242 | 0.405999 | 0.688469 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.129500 | 0.491169 | 0.668226 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.129519 | 0.486348 | 0.661486 | — | — | — |
| ip_host_name.test | RUN | 0.138815 | 0.655349 | 0.759551 | 0.000914 | 0.001121 | 0.001364 |
| ip_host_name_select.test | RUN | 0.138441 | 0.668518 | 0.770475 | 0.000949 | 0.001424 | 0.001225 |
| ip_icmp.test | RUN | 0.710587 | 6.461788 | 5.088230 | 0.000934 | 0.001539 | 0.001338 |
| ip_icmp_select.test | RUN | 0.706279 | 6.615382 | 4.959755 | 0.001010 | 0.001684 | 0.001336 |
| ip_multicast.test | RUN | 0.390708 | 3.165302 | 2.806419 | 0.001117 | 0.001582 | 0.001369 |
| ip_multicast_select.test | RUN | 0.395689 | 3.181491 | 2.802913 | 0.001024 | 0.001691 | 0.001570 |
| ip_resolver_query_base.test | LINK | 0.088001 | 0.267422 | 0.316793 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.087541 | 0.266901 | 0.314502 | — | — | — |
| ip_tcp.test | RUN | 1.047764 | 9.539692 | 7.849639 | 0.001387 | 0.001559 | 0.001672 |
| ip_tcp_select.test | RUN | 1.059941 | 10.025885 | 7.648734 | 0.001321 | 0.002088 | 0.002030 |
| ip_udp.test | RUN | 0.759611 | 6.829599 | 5.349442 | 0.001174 | 0.001603 | 0.001500 |
| ip_udp_select.test | RUN | 0.758846 | 6.949035 | 5.229666 | 0.001171 | 0.001470 | 0.001339 |
| ip_unicast.test | RUN | 0.366269 | 2.928756 | 2.455133 | 0.001074 | 0.001577 | 0.001282 |
| ip_unicast_select.test | RUN | 0.369244 | 2.886372 | 2.409978 | 0.000984 | 0.001415 | 0.001254 |
| ip_v6_only.test | RUN | 0.377440 | 2.982311 | 2.519933 | 0.001068 | 0.001668 | 0.001083 |
| ip_v6_only_select.test | RUN | 0.384905 | 3.109536 | 2.507095 | 0.001038 | 0.001583 | 0.001328 |
| is_read_buffered.test | RUN | 0.260019 | 0.886637 | 1.290410 | 0.000955 | 0.001583 | 0.001266 |
| is_read_buffered_select.test | RUN | 0.262754 | 0.910760 | 1.308673 | 0.000960 | 0.001336 | 0.001168 |
| is_write_buffered.test | RUN | 0.265203 | 0.890010 | 1.285192 | 0.001037 | 0.001474 | 0.001179 |
| is_write_buffered_select.test | RUN | 0.265371 | 0.896522 | 1.323159 | 0.000933 | 0.001580 | 0.001240 |
| local_basic_endpoint.test | LINK | 0.131146 | 0.484565 | 0.676129 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.130567 | 0.492219 | 0.667831 | — | — | — |
| local_connect_pair.test | LINK | 0.358213 | 2.985834 | 2.312296 | — | — | — |
| local_connect_pair_select.test | LINK | 0.364202 | 2.940364 | 2.284829 | — | — | — |
| local_datagram_protocol.test | LINK | 0.476048 | 3.923043 | 3.301523 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.488465 | 3.964871 | 3.224913 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.495631 | 3.870111 | 3.259178 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.494808 | 3.880480 | 3.256657 | — | — | — |
| local_stream_protocol.test | LINK | 0.455900 | 3.653738 | 3.071389 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.466479 | 3.694972 | 3.023183 | — | — | — |
| placeholders.test | LINK | 0.082287 | 0.269024 | 0.318719 | — | — | — |
| placeholders_select.test | LINK | 0.081887 | 0.266161 | 0.322242 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.226198 | 0.752850 | 1.015657 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.235840 | 0.792084 | 1.208625 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.230143 | 0.756220 | 0.981316 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.238510 | 0.790543 | 1.188990 | — | — | — |
| posix_descriptor_base.test | LINK | 0.090729 | 0.276439 | 0.312868 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.090633 | 0.277633 | 0.318143 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.632763 | 3.737437 | 3.134336 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.633848 | 3.805740 | 3.181111 | — | — | — |
| prepend.test | RUN | 0.532740 | 2.980971 | 2.429056 | 0.001367 | 0.001541 | 0.001390 |
| prepend_select.test | RUN | 0.535694 | 3.042300 | 2.427669 | 0.001638 | 0.001358 | 0.001473 |
| random_access_file.test | LINK | 0.306951 | 0.685927 | 0.788951 | — | — | — |
| random_access_file_select.test | LINK | 0.320794 | 0.710519 | 0.997202 | — | — | — |
| read.test | RUN | 1.709630 | 19.005736 | 14.215837 | 0.002199 | 0.001773 | 0.001887 |
| read_select.test | RUN | 1.721368 | 18.834271 | 14.310946 | 0.001952 | 0.001732 | 0.001936 |
| read_at.test | RUN | 1.709249 | 24.980121 | 19.130287 | 0.002517 | 0.002415 | 0.002062 |
| read_at_select.test | RUN | 1.720640 | 24.622717 | 19.121101 | 0.002107 | 0.002436 | 0.002088 |
| read_until.test | RUN | 0.902334 | 7.266378 | 5.181045 | 0.001443 | 0.001624 | 0.001561 |
| read_until_select.test | RUN | 0.911166 | 7.311206 | 5.432384 | 0.001649 | 0.001587 | 0.001519 |
| readable_pipe.test | LINK | 0.558772 | 3.030782 | 2.432955 | — | — | — |
| readable_pipe_select.test | LINK | 0.576234 | 3.147528 | 2.596210 | — | — | — |
| recycling_allocator.test | RUN | 0.169158 | 0.419298 | 0.480325 | 0.001284 | 0.001346 | 0.001326 |
| recycling_allocator_select.test | RUN | 0.162616 | 0.418854 | 0.473060 | 0.001167 | 0.001330 | 0.001119 |
| redirect_disposition.test | LINK | 0.726851 | 4.214270 | 3.755592 | — | — | — |
| redirect_disposition_select.test | LINK | 0.736256 | 4.170318 | 3.702373 | — | — | — |
| redirect_error.test | LINK | 0.648021 | 3.495574 | 3.267097 | — | — | — |
| redirect_error_select.test | LINK | 0.664739 | 3.464009 | 3.228196 | — | — | — |
| registered_buffer.test | LINK | 0.163212 | 0.346708 | 0.435461 | — | — | — |
| registered_buffer_select.test | LINK | 0.161053 | 0.343525 | 0.440449 | — | — | — |
| signal_set.test | RUN | 0.539754 | 2.927572 | 2.289220 | 0.001386 | 0.001434 | 0.001360 |
| signal_set_select.test | RUN | 0.563467 | 3.010949 | 2.479730 | 0.001440 | 0.001493 | 0.001288 |
| signal_set_base.test | LINK | 0.127450 | 0.265478 | 0.314321 | — | — | — |
| signal_set_base_select.test | LINK | 0.131508 | 0.262901 | 0.311864 | — | — | — |
| socket_base.test | RUN | 0.661268 | 4.235737 | 3.481159 | 0.001687 | 0.001250 | 0.001545 |
| socket_base_select.test | RUN | 0.664699 | 4.160824 | 3.448342 | 0.001363 | 0.001562 | 0.001478 |
| spawn.test | RUN | 1.141408 | 7.112698 | 6.141699 | 0.001796 | 0.001836 | 0.001550 |
| spawn_select.test | RUN | 1.151132 | 7.059555 | 6.073412 | 0.001646 | 0.001550 | 0.001632 |
| static_thread_pool.test | RUN | 0.293949 | 0.647169 | 0.776667 | 0.001512 | 0.001310 | 0.001469 |
| static_thread_pool_select.test | RUN | 0.300937 | 0.700666 | 0.981718 | 0.001231 | 0.001200 | 0.001430 |
| steady_timer.test | LINK | 0.334250 | 0.725081 | 1.114271 | — | — | — |
| steady_timer_select.test | LINK | 0.340442 | 0.749586 | 1.128006 | — | — | — |
| strand.test | RUN | 0.712152 | 3.963862 | 3.643092 | 0.002292 | 0.002105 | 0.001909 |
| strand_select.test | RUN | 0.725876 | 3.955484 | 3.589952 | 0.001720 | 0.001811 | 0.001638 |
| stream_file.test | LINK | 0.311289 | 0.627651 | 0.839358 | — | — | — |
| stream_file_select.test | LINK | 0.323497 | 0.639678 | 1.037493 | — | — | — |
| streambuf.test | RUN | 0.192100 | 0.369474 | 0.574924 | 0.000990 | 0.000967 | 0.001316 |
| streambuf_select.test | RUN | 0.179654 | 0.368690 | 0.567973 | 0.001001 | 0.000934 | 0.000901 |
| system_timer.test | LINK | 0.456762 | 2.553050 | 2.129499 | — | — | — |
| system_timer_select.test | LINK | 0.466072 | 2.506428 | 2.053971 | — | — | — |
| system_context.test | LINK | 0.200345 | 0.424584 | 0.478873 | — | — | — |
| system_context_select.test | LINK | 0.210846 | 0.454386 | 0.603725 | — | — | — |
| system_executor.test | LINK | 0.272274 | 1.442487 | 0.972661 | — | — | — |
| system_executor_select.test | LINK | 0.280070 | 1.407752 | 1.074760 | — | — | — |
| this_coro.test | LINK | 0.077211 | 0.160827 | 0.185901 | — | — | — |
| this_coro_select.test | LINK | 0.076735 | 0.160744 | 0.188239 | — | — | — |
| thread_pool.test | RUN | 0.322951 | 1.846626 | 1.260351 | 0.002313 | 0.001704 | 0.001622 |
| thread_pool_select.test | RUN | 0.332971 | 1.875184 | 1.369959 | 0.001746 | 0.001606 | 0.001553 |
| time_traits.test | LINK | 0.168215 | 0.407554 | 0.380997 | — | — | — |
| time_traits_select.test | LINK | 0.169460 | 0.469523 | 0.380633 | — | — | — |
| ts_buffer.test | LINK | 0.165236 | 0.566346 | 0.405282 | — | — | — |
| ts_buffer_select.test | LINK | 0.163666 | 0.561330 | 0.405235 | — | — | — |
| ts_executor.test | LINK | 0.237889 | 0.791027 | 0.639864 | — | — | — |
| ts_executor_select.test | LINK | 0.245668 | 0.834398 | 0.776127 | — | — | — |
| ts_internet.test | LINK | 0.260641 | 0.867607 | 1.101550 | — | — | — |
| ts_internet_select.test | LINK | 0.264868 | 0.890397 | 1.289305 | — | — | — |
| ts_io_context.test | LINK | 0.208060 | 0.659415 | 0.596440 | — | — | — |
| ts_io_context_select.test | LINK | 0.246047 | 0.703842 | 0.982872 | — | — | — |
| ts_net.test | LINK | 0.311760 | 1.043238 | 1.556317 | — | — | — |
| ts_net_select.test | LINK | 0.315087 | 1.068588 | 1.576133 | — | — | — |
| ts_netfwd.test | LINK | 0.307509 | 1.039466 | 1.548160 | — | — | — |
| ts_netfwd_select.test | LINK | 0.314122 | 1.064961 | 1.600628 | — | — | — |
| ts_socket.test | LINK | 0.251035 | 0.817047 | 1.202819 | — | — | — |
| ts_socket_select.test | LINK | 0.257249 | 0.829777 | 1.215391 | — | — | — |
| ts_timer.test | LINK | 0.221999 | 0.731964 | 1.030510 | — | — | — |
| ts_timer_select.test | LINK | 0.228203 | 0.753825 | 1.060217 | — | — | — |
| use_awaitable.test | LINK | 0.075055 | 0.242450 | 0.295079 | — | — | — |
| use_awaitable_select.test | LINK | 0.075888 | 0.241631 | 0.295452 | — | — | — |
| wait_traits.test | LINK | 0.075764 | 0.243113 | 0.287017 | — | — | — |
| wait_traits_select.test | LINK | 0.074904 | 0.246033 | 0.285557 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.074794 | 0.241950 | 0.283382 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.075594 | 0.241878 | 0.283231 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.074796 | 0.243780 | 0.284931 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.075868 | 0.240965 | 0.285429 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.075293 | 0.243359 | 0.284035 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.074843 | 0.240027 | 0.281935 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.074719 | 0.241833 | 0.286769 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.074297 | 0.239692 | 0.288722 | — | — | — |
| windows_object_handle.test | LINK | 0.209366 | 0.673095 | 0.777899 | — | — | — |
| windows_object_handle_select.test | LINK | 0.216212 | 0.705104 | 0.989335 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.220133 | 0.709713 | 0.864156 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.229386 | 0.742248 | 1.060365 | — | — | — |
| windows_random_access_handle.test | LINK | 0.206828 | 0.673981 | 0.787456 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.217727 | 0.713860 | 0.986108 | — | — | — |
| windows_stream_handle.test | LINK | 0.207183 | 0.671641 | 0.764746 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.219905 | 0.712674 | 0.970569 | — | — | — |
| writable_pipe.test | LINK | 0.478738 | 2.998641 | 2.479941 | — | — | — |
| writable_pipe_select.test | LINK | 0.588408 | 3.106387 | 2.621263 | — | — | — |
| write.test | RUN | 1.706607 | 15.289979 | 13.764507 | 0.001996 | 0.001759 | 0.001776 |
| write_select.test | RUN | 1.645158 | 15.382646 | 13.905604 | 0.001953 | 0.001958 | 0.001736 |
| write_at.test | RUN | 1.761337 | 20.695470 | 17.519983 | 0.002333 | 0.001984 | 0.001991 |
| write_at_select.test | RUN | 1.779382 | 20.738666 | 17.683698 | 0.002176 | 0.002093 | 0.002074 |
| any_executor.test | RUN | 0.701270 | 6.789641 | 5.760539 | 0.001893 | 0.001603 | 0.001753 |
| blocking.test | RUN | 1.550282 | 9.139887 | 11.627553 | 0.003672 | 0.003211 | 0.003325 |
| blocking_adaptation.test | RUN | 0.786004 | 3.895430 | 5.176698 | 0.002128 | 0.002052 | 0.002160 |
| context_as.test | RUN | 0.451062 | 2.696551 | 1.759458 | 0.001550 | 0.001365 | 0.001482 |
| executor.test | RUN | 0.114265 | 0.251027 | 0.307461 | 0.001464 | 0.001226 | 0.001202 |
| inline_exception_handling.test | RUN | 1.522316 | 8.467126 | 11.630431 | 0.003322 | 0.002342 | 0.002379 |
| invocable_archetype.test | RUN | 0.110098 | 0.244251 | 0.313996 | 0.001365 | 0.001341 | 0.001357 |
| mapping.test | RUN | 1.479459 | 8.494543 | 11.034809 | 0.002717 | 0.002360 | 0.002462 |
| outstanding_work.test | RUN | 0.714197 | 3.704295 | 4.980270 | 0.002152 | 0.002162 | 0.002066 |
| prefer_only.test | RUN | 0.229642 | 1.469996 | 1.108199 | 0.001200 | 0.001306 | 0.001246 |
| relationship.test | RUN | 0.596440 | 3.217401 | 4.960702 | 0.001574 | 0.001672 | 0.002247 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.010× | 1.004×, 1.017× | 0.991× |
| clang | 1.001× | 0.997×, 1.006× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 10 | 0.001210s | 0.001206s | 0.001211s | byte equality observed |
| any_completion_executor_select.test | 9 | 0.001216s | 0.001218s | 0.001212s | byte equality observed |
| any_completion_handler.test | 10 | 0.001021s | 0.001005s | 0.000993s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001018s | 0.001010s | 0.000995s | byte equality observed |
| any_io_executor.test | 3 | 0.001196s | 0.001247s | 0.001226s | byte equality observed |
| any_io_executor_select.test | 10 | 0.001211s | 0.001203s | 0.001213s | byte equality observed |
| append.test | 10 | 0.000967s | 0.000959s | 0.000955s | byte equality observed |
| append_select.test | 10 | 0.000955s | 0.000936s | 0.000925s | byte equality observed |
| as_tuple.test | 10 | 0.001018s | 0.001005s | 0.001011s | byte equality observed |
| as_tuple_select.test | 10 | 0.000967s | 0.000959s | 0.000913s | byte equality observed |
| bind_allocator.test | 1 | 0.001505s | 0.001494s | 0.001471s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001219s | 0.001158s | 0.001136s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000894s | 0.000907s | 0.000895s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000791s | 0.000799s | 0.000793s | byte equality observed |
| bind_executor.test | 1 | 0.001517s | 0.001500s | 0.001558s | byte equality observed |
| bind_executor_select.test | 1 | 0.001752s | 0.001775s | 0.001765s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000929s | 0.000885s | 0.000884s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000870s | 0.000857s | 0.000875s | byte equality observed |
| buffer.test | 10 | 0.000819s | 0.000813s | 0.000823s | byte equality observed |
| buffer_select.test | 10 | 0.000812s | 0.000824s | 0.000816s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001010s | 0.001015s | 0.001052s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.000976s | 0.000994s | 0.000994s | byte equality observed |
| buffered_stream.test | 10 | 0.001001s | 0.000982s | 0.000971s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000992s | 0.000987s | 0.000990s | byte equality observed |
| buffered_write_stream.test | 10 | 0.000980s | 0.000991s | 0.000983s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000982s | 0.000989s | 0.000985s | byte equality observed |
| buffers_iterator.test | 10 | 0.000808s | 0.000795s | 0.000806s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000790s | 0.000766s | 0.000753s | byte equality observed |
| cancel_after.test | 1 | 0.003530s | 0.003567s | 0.003569s | byte equality observed |
| cancel_after_select.test | 1 | 0.002814s | 0.002844s | 0.002999s | byte equality observed |
| cancel_at.test | 1 | 0.003542s | 0.003631s | 0.003684s | byte equality observed |
| cancel_at_select.test | 1 | 0.003453s | 0.003769s | 0.003628s | byte equality observed |
| co_composed.test | 10 | 0.000864s | 0.000869s | 0.000834s | byte equality observed |
| co_composed_select.test | 10 | 0.000803s | 0.000783s | 0.000757s | byte equality observed |
| compose.test | 1 | 0.001567s | 0.001499s | 0.001605s | byte equality observed |
| compose_select.test | 1 | 0.001227s | 0.001253s | 0.001227s | byte equality observed |
| composed.test | 1 | 0.001842s | 0.001893s | 0.001820s | byte equality observed |
| composed_select.test | 1 | 0.001426s | 0.001452s | 0.001500s | byte equality observed |
| config.test | 10 | 0.000916s | 0.000926s | 0.000906s | byte equality observed |
| config_select.test | 10 | 0.000859s | 0.000855s | 0.000853s | byte equality observed |
| connect_pipe.test | 10 | 0.000882s | 0.000864s | 0.000888s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000871s | 0.000854s | 0.000864s | byte equality observed |
| consign.test | 10 | 0.000863s | 0.000848s | 0.000845s | byte equality observed |
| consign_select.test | 10 | 0.000809s | 0.000820s | 0.000798s | byte equality observed |
| deadline_timer.test | 1 | 0.002327s | 0.002345s | 0.002416s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002019s | 0.002015s | 0.002113s | byte equality observed |
| deferred.test | 10 | 0.000791s | 0.000813s | 0.000842s | byte equality observed |
| deferred_select.test | 10 | 0.000739s | 0.000729s | 0.000755s | byte equality observed |
| disposition.test | 10 | 0.000781s | 0.000774s | 0.000784s | byte equality observed |
| disposition_select.test | 10 | 0.000779s | 0.000788s | 0.000781s | byte equality observed |
| error.test | 10 | 0.000764s | 0.000760s | 0.000763s | byte equality observed |
| error_select.test | 10 | 0.000757s | 0.000759s | 0.000767s | byte equality observed |
| inline_executor.test | 10 | 0.000766s | 0.000759s | 0.000769s | byte equality observed |
| inline_executor_select.test | 10 | 0.000755s | 0.000759s | 0.000759s | byte equality observed |
| inline_or_executor.test | 10 | 0.000778s | 0.000776s | 0.000771s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000769s | 0.000766s | 0.000768s | byte equality observed |
| io_context.test | 1 | 0.001843s | 0.001846s | 0.001926s | byte equality observed |
| io_context_select.test | 1 | 0.002168s | 0.002196s | 0.002293s | byte equality observed |
| io_context_strand.test | 1 | 0.002110s | 0.002126s | 0.002215s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001775s | 0.001818s | 0.001870s | byte equality observed |
| ip_host_name.test | 10 | 0.000834s | 0.000850s | 0.000850s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000743s | 0.000751s | 0.000742s | byte equality observed |
| ip_icmp.test | 10 | 0.000774s | 0.000778s | 0.000760s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000780s | 0.000784s | 0.000758s | byte equality observed |
| ip_multicast.test | 10 | 0.000840s | 0.000845s | 0.000822s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000824s | 0.000819s | 0.000828s | byte equality observed |
| ip_tcp.test | 10 | 0.001043s | 0.001035s | 0.001041s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001006s | 0.000996s | 0.001000s | byte equality observed |
| ip_udp.test | 10 | 0.000851s | 0.000854s | 0.000841s | byte equality observed |
| ip_udp_select.test | 10 | 0.000839s | 0.000842s | 0.000822s | byte equality observed |
| ip_unicast.test | 10 | 0.000808s | 0.000812s | 0.000806s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000805s | 0.000802s | 0.000790s | byte equality observed |
| ip_v6_only.test | 10 | 0.000809s | 0.000813s | 0.000803s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000806s | 0.000792s | 0.000782s | byte equality observed |
| is_read_buffered.test | 10 | 0.000749s | 0.000745s | 0.000738s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000733s | 0.000735s | 0.000739s | byte equality observed |
| is_write_buffered.test | 10 | 0.000733s | 0.000734s | 0.000744s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000749s | 0.000736s | 0.000739s | byte equality observed |
| prepend.test | 10 | 0.000807s | 0.000807s | 0.000802s | byte equality observed |
| prepend_select.test | 10 | 0.000784s | 0.000792s | 0.000785s | byte equality observed |
| read.test | 10 | 0.001093s | 0.001091s | 0.001058s | byte equality observed |
| read_at.test | 10 | 0.001320s | 0.001439s | 0.001319s | byte equality observed |
| read_at_select.test | 10 | 0.001307s | 0.001434s | 0.001302s | byte equality observed |
| read_select.test | 10 | 0.001099s | 0.001184s | 0.001063s | byte equality observed |
| read_until.test | 10 | 0.000904s | 0.000963s | 0.000876s | byte equality observed |
| read_until_select.test | 10 | 0.000904s | 0.000958s | 0.000906s | byte equality observed |
| recycling_allocator.test | 10 | 0.000788s | 0.000805s | 0.000778s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000792s | 0.000781s | 0.000809s | byte equality observed |
| signal_set.test | 10 | 0.000831s | 0.000829s | 0.000835s | byte equality observed |
| signal_set_select.test | 10 | 0.000837s | 0.000807s | 0.000826s | byte equality observed |
| socket_base.test | 10 | 0.000893s | 0.000878s | 0.000896s | byte equality observed |
| socket_base_select.test | 10 | 0.000895s | 0.000895s | 0.000887s | byte equality observed |
| spawn.test | 10 | 0.000984s | 0.000962s | 0.000967s | byte equality observed |
| spawn_select.test | 10 | 0.000971s | 0.000974s | 0.000975s | byte equality observed |
| static_thread_pool.test | 10 | 0.000818s | 0.000790s | 0.000796s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000781s | 0.000744s | 0.000756s | byte equality observed |
| strand.test | 1 | 0.001761s | 0.001804s | 0.001759s | byte equality observed |
| strand_select.test | 1 | 0.001448s | 0.001429s | 0.001468s | byte equality observed |
| streambuf.test | 10 | 0.000872s | 0.000868s | 0.000847s | byte equality observed |
| streambuf_select.test | 10 | 0.000840s | 0.000843s | 0.000852s | byte equality observed |
| thread_pool.test | 10 | 0.001542s | 0.001567s | 0.001547s | byte equality observed |
| thread_pool_select.test | 10 | 0.001524s | 0.001553s | 0.001599s | byte equality observed |
| write.test | 10 | 0.001200s | 0.001173s | 0.001174s | byte equality observed |
| write_at.test | 10 | 0.001295s | 0.001309s | 0.001307s | byte equality observed |
| write_at_select.test | 10 | 0.001289s | 0.001321s | 0.001253s | byte equality observed |
| write_select.test | 10 | 0.001189s | 0.001151s | 0.001185s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
