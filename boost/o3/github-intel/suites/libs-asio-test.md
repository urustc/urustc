# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.526995 | 3.416787 | 2.924053 | 0.001622 | 0.002016 | 0.001718 |
| any_completion_executor_select.test | RUN | 0.536478 | 3.438775 | 3.068325 | 0.001734 | 0.001996 | 0.001786 |
| any_completion_handler.test | RUN | 0.600831 | 3.151260 | 2.689272 | 0.001431 | 0.001397 | 0.001718 |
| any_completion_handler_select.test | RUN | 0.623198 | 3.244118 | 2.903405 | 0.001672 | 0.001503 | 0.001585 |
| any_io_executor.test | RUN | 0.560639 | 3.682753 | 3.285572 | 0.001789 | 0.001958 | 0.002015 |
| any_io_executor_select.test | RUN | 0.573468 | 3.634995 | 3.333937 | 0.001684 | 0.001926 | 0.001774 |
| append.test | RUN | 0.520996 | 2.932870 | 2.465812 | 0.001338 | 0.001524 | 0.001413 |
| append_select.test | RUN | 0.526157 | 3.030053 | 2.399589 | 0.001265 | 0.001540 | 0.001330 |
| as_tuple.test | RUN | 0.669800 | 3.589538 | 3.429826 | 0.001534 | 0.001549 | 0.001371 |
| as_tuple_select.test | RUN | 0.680192 | 3.532463 | 3.400582 | 0.001422 | 0.001493 | 0.001366 |
| associated_allocator.test | LINK | 0.133422 | 0.292736 | 0.366712 | — | — | — |
| associated_allocator_select.test | LINK | 0.136115 | 0.287525 | 0.355680 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.151205 | 0.312383 | 0.385411 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.146718 | 0.316562 | 0.386469 | — | — | — |
| associated_executor.test | LINK | 0.214357 | 0.544045 | 0.634593 | — | — | — |
| associated_executor_select.test | LINK | 0.214008 | 0.543436 | 0.636102 | — | — | — |
| associated_immediate_executor.test | LINK | 0.196387 | 0.502526 | 0.574605 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.197105 | 0.501998 | 0.572743 | — | — | — |
| associator.test | LINK | 0.112129 | 0.234679 | 0.297014 | — | — | — |
| associator_select.test | LINK | 0.108689 | 0.238968 | 0.302622 | — | — | — |
| awaitable.test | LINK | 0.107547 | 0.237725 | 0.300546 | — | — | — |
| awaitable_select.test | LINK | 0.113786 | 0.237234 | 0.295250 | — | — | — |
| basic_datagram_socket.test | LINK | 0.345142 | 0.750163 | 1.137748 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.350259 | 0.781471 | 1.141818 | — | — | — |
| basic_deadline_timer.test | LINK | 0.411010 | 0.889249 | 1.276034 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.425341 | 0.901278 | 1.308835 | — | — | — |
| basic_file.test | LINK | 0.115864 | 0.241918 | 0.299485 | — | — | — |
| basic_file_select.test | LINK | 0.113122 | 0.231537 | 0.287981 | — | — | — |
| basic_random_access_file.test | LINK | 0.113686 | 0.238036 | 0.288391 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.114761 | 0.237733 | 0.296409 | — | — | — |
| basic_raw_socket.test | LINK | 0.341712 | 0.753990 | 1.123092 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.347211 | 0.771818 | 1.141842 | — | — | — |
| basic_readable_pipe.test | LINK | 0.329038 | 0.739303 | 0.970599 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.342738 | 0.774860 | 1.159442 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.350119 | 0.764476 | 1.124739 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.357971 | 0.775263 | 1.148367 | — | — | — |
| basic_signal_set.test | LINK | 0.322594 | 0.700167 | 0.884581 | — | — | — |
| basic_signal_set_select.test | LINK | 0.341230 | 0.750332 | 1.094573 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.350611 | 0.762577 | 1.130736 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.362494 | 0.781637 | 1.156790 | — | — | — |
| basic_stream_file.test | LINK | 0.110937 | 0.242965 | 0.301717 | — | — | — |
| basic_stream_file_select.test | LINK | 0.109733 | 0.244161 | 0.297333 | — | — | — |
| basic_stream_socket.test | LINK | 0.346431 | 0.758142 | 1.127782 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.356193 | 0.768381 | 1.139534 | — | — | — |
| basic_streambuf.test | LINK | 0.166245 | 0.343767 | 0.434986 | — | — | — |
| basic_streambuf_select.test | LINK | 0.168470 | 0.351040 | 0.432799 | — | — | — |
| basic_waitable_timer.test | LINK | 0.323618 | 0.718842 | 1.050393 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.329138 | 0.735523 | 1.068337 | — | — | — |
| basic_writable_pipe.test | LINK | 0.331946 | 0.725901 | 0.966754 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.345459 | 0.783974 | 1.190541 | — | — | — |
| bind_allocator.test | RUN | 0.564930 | 2.954391 | 2.664199 | 0.001811 | 0.001691 | 0.001574 |
| bind_allocator_select.test | RUN | 0.573623 | 2.989922 | 2.610905 | 0.001448 | 0.001763 | 0.001630 |
| bind_cancellation_slot.test | RUN | 0.576836 | 3.001585 | 2.661044 | 0.001027 | 0.001015 | 0.001005 |
| bind_cancellation_slot_select.test | RUN | 0.592282 | 2.982295 | 2.604362 | 0.001062 | 0.001001 | 0.000989 |
| bind_executor.test | RUN | 0.390605 | 2.041645 | 1.700727 | 0.001728 | 0.001590 | 0.001736 |
| bind_executor_select.test | RUN | 0.394722 | 2.079397 | 1.684679 | 0.001644 | 0.001449 | 0.001516 |
| bind_immediate_executor.test | RUN | 0.294987 | 1.681820 | 1.071536 | 0.000992 | 0.000990 | 0.000970 |
| bind_immediate_executor_select.test | RUN | 0.300306 | 1.645502 | 1.172109 | 0.000990 | 0.000928 | 0.000965 |
| buffer.test | RUN | 0.173368 | 0.688317 | 0.627206 | 0.000934 | 0.000959 | 0.000900 |
| buffer_select.test | RUN | 0.171454 | 0.688598 | 0.623111 | 0.000911 | 0.001291 | 0.000908 |
| buffer_registration.test | LINK | 0.137111 | 0.342432 | 0.366707 | — | — | — |
| buffer_registration_select.test | LINK | 0.136365 | 0.338091 | 0.364571 | — | — | — |
| buffered_read_stream.test | RUN | 0.652935 | 4.554256 | 3.905111 | 0.001367 | 0.001590 | 0.001530 |
| buffered_read_stream_select.test | RUN | 0.660087 | 4.535782 | 3.754345 | 0.001228 | 0.001397 | 0.001798 |
| buffered_stream.test | RUN | 0.897039 | 7.243452 | 6.833210 | 0.001802 | 0.001663 | 0.001782 |
| buffered_stream_select.test | RUN | 0.930602 | 7.324116 | 6.564979 | 0.001628 | 0.001804 | 0.001507 |
| buffered_write_stream.test | RUN | 1.086879 | 6.314875 | 5.824722 | 0.001868 | 0.001706 | 0.001715 |
| buffered_write_stream_select.test | RUN | 1.108524 | 6.382289 | 5.578138 | 0.001749 | 0.001730 | 0.001652 |
| buffers_iterator.test | RUN | 0.212512 | 0.554557 | 0.888406 | 0.001239 | 0.001177 | 0.001252 |
| buffers_iterator_select.test | RUN | 0.214426 | 0.554628 | 0.879550 | 0.001200 | 0.001285 | 0.001229 |
| cancel_after.test | RUN | 0.869124 | 4.891213 | 4.171648 | 0.003803 | 0.003919 | 0.003628 |
| cancel_after_select.test | RUN | 0.892870 | 4.866634 | 4.140873 | 0.003494 | 0.003038 | 0.003094 |
| cancel_at.test | RUN | 0.765395 | 4.422428 | 4.128180 | 0.003468 | 0.003052 | 0.003357 |
| cancel_at_select.test | RUN | 0.729834 | 4.374622 | 4.010846 | 0.003518 | 0.002964 | 0.003400 |
| cancellation_signal.test | LINK | 0.100375 | 0.199064 | 0.261107 | — | — | — |
| cancellation_signal_select.test | LINK | 0.098133 | 0.197948 | 0.254179 | — | — | — |
| cancellation_state.test | LINK | 0.101999 | 0.198035 | 0.372895 | — | — | — |
| cancellation_state_select.test | LINK | 0.114290 | 0.201117 | 0.363113 | — | — | — |
| cancellation_type.test | LINK | 0.109103 | 0.157407 | 0.294437 | — | — | — |
| cancellation_type_select.test | LINK | 0.113198 | 0.157029 | 0.293642 | — | — | — |
| co_composed.test | RUN | 0.109703 | 0.156708 | 0.295406 | 0.001199 | 0.000892 | 0.001192 |
| co_composed_select.test | RUN | 0.113451 | 0.173817 | 0.296152 | 0.001211 | 0.001307 | 0.001172 |
| co_spawn.test | LINK | 0.113405 | 0.207451 | 0.289963 | — | — | — |
| co_spawn_select.test | LINK | 0.110145 | 0.236517 | 0.295400 | — | — | — |
| completion_condition.test | LINK | 0.143979 | 0.368084 | 0.396954 | — | — | — |
| completion_condition_select.test | LINK | 0.142496 | 0.375076 | 0.399887 | — | — | — |
| compose.test | RUN | 0.697444 | 3.710905 | 3.368965 | 0.001992 | 0.002014 | 0.001760 |
| compose_select.test | RUN | 0.706417 | 3.697160 | 3.355545 | 0.002018 | 0.001488 | 0.001876 |
| composed.test | RUN | 0.691947 | 3.675031 | 3.285731 | 0.001550 | 0.001562 | 0.001580 |
| composed_select.test | RUN | 0.671411 | 3.608983 | 3.251332 | 0.001454 | 0.001473 | 0.001495 |
| config.test | RUN | 0.359546 | 2.317770 | 1.422288 | 0.001360 | 0.001462 | 0.001404 |
| config_select.test | RUN | 0.390700 | 2.518456 | 1.578440 | 0.001400 | 0.001354 | 0.001381 |
| connect.test | LINK | 1.095253 | 7.882370 | 7.075487 | — | — | — |
| connect_select.test | LINK | 1.104673 | 7.903908 | 7.127595 | — | — | — |
| connect_pipe.test | RUN | 0.589561 | 3.001840 | 2.593978 | 0.001387 | 0.001539 | 0.001582 |
| connect_pipe_select.test | RUN | 0.606627 | 3.098516 | 2.768392 | 0.001318 | 0.001527 | 0.001425 |
| consign.test | RUN | 0.519007 | 2.937052 | 2.410292 | 0.001462 | 0.001296 | 0.001421 |
| consign_select.test | RUN | 0.523936 | 2.984792 | 2.377872 | 0.001381 | 0.001469 | 0.001390 |
| coroutine.test | LINK | 0.112510 | 0.280002 | 0.337817 | — | — | — |
| coroutine_select.test | LINK | 0.114131 | 0.279963 | 0.328814 | — | — | — |
| deadline_timer.test | RUN | 0.749689 | 3.866350 | 3.468013 | 0.002594 | 0.003417 | 0.002906 |
| deadline_timer_select.test | RUN | 0.752351 | 3.810524 | 3.438188 | 0.002668 | 0.002939 | 0.002868 |
| deferred.test | RUN | 0.122689 | 0.258949 | 0.325110 | 0.001202 | 0.001240 | 0.001469 |
| deferred_select.test | RUN | 0.120433 | 0.260689 | 0.323810 | 0.001296 | 0.001166 | 0.001387 |
| detached.test | LINK | 0.134598 | 0.287297 | 0.357062 | — | — | — |
| detached_select.test | LINK | 0.138292 | 0.289474 | 0.352268 | — | — | — |
| disposition.test | RUN | 0.129713 | 0.695265 | 0.663838 | 0.000980 | 0.001316 | 0.001567 |
| disposition_select.test | RUN | 0.128219 | 0.689824 | 0.660248 | 0.000957 | 0.001276 | 0.001581 |
| error.test | RUN | 0.120661 | 0.666195 | 0.621501 | 0.000949 | 0.001347 | 0.001423 |
| error_select.test | RUN | 0.118164 | 0.668210 | 0.606374 | 0.001007 | 0.001384 | 0.001398 |
| file_base.test | LINK | 0.148824 | 0.549629 | 0.652527 | — | — | — |
| file_base_select.test | LINK | 0.147535 | 0.549573 | 0.626831 | — | — | — |
| fwd_first.test | LINK | 0.344521 | 0.938326 | 1.169313 | — | — | — |
| fwd_last.test | LINK | 0.343753 | 0.801007 | 1.171997 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.128466 | 0.320799 | 0.415810 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.125766 | 0.318624 | 0.414456 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.547517 | 2.976653 | 2.488879 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.544304 | 3.073495 | 2.436174 | — | — | — |
| generic_raw_protocol.test | LINK | 0.551285 | 2.991124 | 2.466102 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.578077 | 3.074323 | 2.422673 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.475394 | 2.532610 | 2.095285 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.473376 | 2.565010 | 2.070232 | — | — | — |
| generic_stream_protocol.test | LINK | 0.507623 | 2.729563 | 2.242983 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.503497 | 2.786966 | 2.231533 | — | — | — |
| high_resolution_timer.test | LINK | 0.219557 | 0.475598 | 0.654647 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.221346 | 0.489767 | 0.663799 | — | — | — |
| immediate.test | LINK | 0.151511 | 0.366200 | 0.398172 | — | — | — |
| immediate_select.test | LINK | 0.148902 | 0.368406 | 0.394529 | — | — | — |
| inline_executor.test | RUN | 0.185563 | 0.584231 | 0.609235 | 0.000941 | 0.000944 | 0.000989 |
| inline_executor_select.test | RUN | 0.182108 | 0.573805 | 0.605859 | 0.000965 | 0.000975 | 0.000988 |
| inline_or_executor.test | RUN | 0.302740 | 1.759653 | 1.213705 | 0.001009 | 0.000997 | 0.000942 |
| inline_or_executor_select.test | RUN | 0.310215 | 1.811489 | 1.318372 | 0.000928 | 0.000993 | 0.000907 |
| io_context.test | RUN | 0.431241 | 2.704906 | 2.143305 | 0.001889 | 0.001888 | 0.001793 |
| io_context_select.test | RUN | 0.439163 | 2.650059 | 2.096033 | 0.001684 | 0.001831 | 0.001721 |
| io_context_strand.test | RUN | 0.412940 | 2.284589 | 1.830846 | 0.001823 | 0.001823 | 0.001635 |
| io_context_strand_select.test | RUN | 0.416994 | 2.256605 | 1.819605 | 0.001653 | 0.001701 | 0.001738 |
| ip_address.test | LINK | 0.157899 | 0.513144 | 0.508693 | — | — | — |
| ip_address_select.test | LINK | 0.157283 | 0.514436 | 0.508696 | — | — | — |
| ip_address_v4.test | LINK | 0.155355 | 0.549892 | 0.897276 | — | — | — |
| ip_address_v4_select.test | LINK | 0.155915 | 0.548382 | 0.896786 | — | — | — |
| ip_address_v6.test | LINK | 0.191361 | 0.714376 | 1.116147 | — | — | — |
| ip_address_v6_select.test | LINK | 0.188841 | 0.714374 | 1.100114 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.132902 | 0.343279 | 0.698430 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.132947 | 0.337954 | 0.698503 | — | — | — |
| ip_basic_resolver.test | LINK | 0.220253 | 0.532514 | 1.047508 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.224856 | 0.506568 | 1.066164 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.075433 | 0.222115 | 0.294037 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.075257 | 0.238819 | 0.295265 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.136509 | 0.496651 | 0.676181 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.132949 | 0.491419 | 0.674105 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.127657 | 0.481155 | 0.650403 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.124913 | 0.477440 | 0.648260 | — | — | — |
| ip_host_name.test | RUN | 0.135989 | 0.644840 | 0.749817 | 0.000923 | 0.001329 | 0.001111 |
| ip_host_name_select.test | RUN | 0.135333 | 0.653143 | 0.745245 | 0.000875 | 0.001383 | 0.001207 |
| ip_icmp.test | RUN | 0.668875 | 6.396617 | 5.026633 | 0.000975 | 0.001379 | 0.001185 |
| ip_icmp_select.test | RUN | 0.664895 | 6.518423 | 4.914413 | 0.000954 | 0.001546 | 0.001200 |
| ip_multicast.test | RUN | 0.381721 | 3.159073 | 2.799321 | 0.001096 | 0.001717 | 0.001466 |
| ip_multicast_select.test | RUN | 0.386711 | 3.149256 | 2.770900 | 0.001004 | 0.001315 | 0.001510 |
| ip_resolver_query_base.test | LINK | 0.084538 | 0.263114 | 0.311325 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.083900 | 0.265366 | 0.310746 | — | — | — |
| ip_tcp.test | RUN | 0.971369 | 9.394085 | 7.833031 | 0.001366 | 0.001855 | 0.002043 |
| ip_tcp_select.test | RUN | 0.973986 | 9.855697 | 7.541771 | 0.001288 | 0.001751 | 0.001892 |
| ip_udp.test | RUN | 0.700630 | 6.747581 | 5.336862 | 0.001105 | 0.001451 | 0.001559 |
| ip_udp_select.test | RUN | 0.696941 | 6.898187 | 5.146132 | 0.001023 | 0.001696 | 0.001433 |
| ip_unicast.test | RUN | 0.349825 | 2.853463 | 2.459215 | 0.001015 | 0.001332 | 0.001405 |
| ip_unicast_select.test | RUN | 0.354275 | 2.882464 | 2.415893 | 0.000965 | 0.001503 | 0.001328 |
| ip_v6_only.test | RUN | 0.363650 | 2.964954 | 2.568745 | 0.000986 | 0.001430 | 0.001164 |
| ip_v6_only_select.test | RUN | 0.371723 | 3.044690 | 2.516846 | 0.000982 | 0.001308 | 0.001329 |
| is_read_buffered.test | RUN | 0.253049 | 0.863441 | 1.321470 | 0.000875 | 0.001213 | 0.001090 |
| is_read_buffered_select.test | RUN | 0.258167 | 0.879946 | 1.340921 | 0.000921 | 0.001266 | 0.001114 |
| is_write_buffered.test | RUN | 0.251007 | 0.863883 | 1.290580 | 0.001000 | 0.001149 | 0.001280 |
| is_write_buffered_select.test | RUN | 0.255920 | 0.880331 | 1.306941 | 0.000876 | 0.001157 | 0.001164 |
| local_basic_endpoint.test | LINK | 0.126279 | 0.484065 | 0.659061 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.125110 | 0.488078 | 0.660376 | — | — | — |
| local_connect_pair.test | LINK | 0.337217 | 2.870536 | 2.307994 | — | — | — |
| local_connect_pair_select.test | LINK | 0.340448 | 2.894777 | 2.295981 | — | — | — |
| local_datagram_protocol.test | LINK | 0.464943 | 3.796378 | 3.259557 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.470473 | 3.801122 | 3.174993 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.469591 | 3.766867 | 3.215179 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.472557 | 3.819640 | 3.221952 | — | — | — |
| local_stream_protocol.test | LINK | 0.437291 | 3.594285 | 3.108382 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.444056 | 3.594295 | 3.062509 | — | — | — |
| placeholders.test | LINK | 0.081047 | 0.263745 | 0.308145 | — | — | — |
| placeholders_select.test | LINK | 0.079662 | 0.263688 | 0.312494 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.224621 | 0.742988 | 0.963797 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.228303 | 0.780511 | 1.179944 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.223759 | 0.740685 | 0.976359 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.228202 | 0.787816 | 1.183236 | — | — | — |
| posix_descriptor_base.test | LINK | 0.088811 | 0.275239 | 0.320049 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.087313 | 0.279179 | 0.322350 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.450570 | 3.636067 | 3.077542 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.459945 | 3.704226 | 3.106004 | — | — | — |
| prepend.test | RUN | 0.394043 | 2.972630 | 2.431381 | 0.001509 | 0.001643 | 0.001460 |
| prepend_select.test | RUN | 0.433184 | 2.987263 | 2.402838 | 0.001439 | 0.001268 | 0.001312 |
| random_access_file.test | LINK | 0.293517 | 0.675140 | 0.784277 | — | — | — |
| random_access_file_select.test | LINK | 0.313643 | 0.709408 | 0.982799 | — | — | — |
| read.test | RUN | 1.646490 | 18.422616 | 14.057404 | 0.001922 | 0.001795 | 0.002108 |
| read_select.test | RUN | 1.670263 | 18.316399 | 14.180354 | 0.001788 | 0.001845 | 0.001822 |
| read_at.test | RUN | 1.671083 | 24.324096 | 19.015362 | 0.002136 | 0.002549 | 0.002142 |
| read_at_select.test | RUN | 1.670354 | 24.368318 | 19.049132 | 0.001952 | 0.002458 | 0.002188 |
| read_until.test | RUN | 0.862254 | 7.187510 | 5.229889 | 0.001483 | 0.001516 | 0.001550 |
| read_until_select.test | RUN | 0.885590 | 7.264830 | 5.373959 | 0.001508 | 0.001573 | 0.001399 |
| readable_pipe.test | LINK | 0.538940 | 3.004848 | 2.420546 | — | — | — |
| readable_pipe_select.test | LINK | 0.552870 | 3.164690 | 2.574936 | — | — | — |
| recycling_allocator.test | RUN | 0.159028 | 0.416044 | 0.478407 | 0.001244 | 0.001189 | 0.001410 |
| recycling_allocator_select.test | RUN | 0.156570 | 0.425774 | 0.477385 | 0.001093 | 0.001239 | 0.001152 |
| redirect_disposition.test | LINK | 0.695355 | 4.218996 | 3.627515 | — | — | — |
| redirect_disposition_select.test | LINK | 0.700478 | 4.199570 | 3.595448 | — | — | — |
| redirect_error.test | LINK | 0.621526 | 3.490008 | 3.189300 | — | — | — |
| redirect_error_select.test | LINK | 0.628817 | 3.496872 | 3.195256 | — | — | — |
| registered_buffer.test | LINK | 0.155754 | 0.342458 | 0.422355 | — | — | — |
| registered_buffer_select.test | LINK | 0.152992 | 0.341616 | 0.424102 | — | — | — |
| signal_set.test | RUN | 0.509678 | 2.922138 | 2.306764 | 0.001227 | 0.001423 | 0.001332 |
| signal_set_select.test | RUN | 0.524315 | 3.010115 | 2.508806 | 0.001201 | 0.001577 | 0.001333 |
| signal_set_base.test | LINK | 0.127525 | 0.268985 | 0.315725 | — | — | — |
| signal_set_base_select.test | LINK | 0.120378 | 0.258795 | 0.314926 | — | — | — |
| socket_base.test | RUN | 0.625178 | 4.252717 | 3.433592 | 0.001309 | 0.001539 | 0.001311 |
| socket_base_select.test | RUN | 0.633697 | 4.169007 | 3.421657 | 0.001365 | 0.001330 | 0.001495 |
| spawn.test | RUN | 1.095480 | 7.103357 | 5.889163 | 0.001432 | 0.001637 | 0.001556 |
| spawn_select.test | RUN | 1.108958 | 7.049912 | 5.857096 | 0.001528 | 0.001648 | 0.001656 |
| static_thread_pool.test | RUN | 0.283369 | 0.649078 | 0.770987 | 0.001314 | 0.001391 | 0.001311 |
| static_thread_pool_select.test | RUN | 0.297207 | 0.698627 | 0.982108 | 0.001256 | 0.001221 | 0.001180 |
| steady_timer.test | LINK | 0.320848 | 0.726849 | 1.053371 | — | — | — |
| steady_timer_select.test | LINK | 0.324066 | 0.755143 | 1.082806 | — | — | — |
| strand.test | RUN | 0.676510 | 3.991661 | 3.578171 | 0.002021 | 0.002367 | 0.002010 |
| strand_select.test | RUN | 0.691543 | 3.940775 | 3.473054 | 0.001914 | 0.001719 | 0.001734 |
| stream_file.test | LINK | 0.295743 | 0.666676 | 0.789427 | — | — | — |
| stream_file_select.test | LINK | 0.307928 | 0.692481 | 0.999928 | — | — | — |
| streambuf.test | RUN | 0.168329 | 0.455921 | 0.558717 | 0.000966 | 0.001035 | 0.001408 |
| streambuf_select.test | RUN | 0.143868 | 0.382725 | 0.523900 | 0.000921 | 0.001042 | 0.001396 |
| system_timer.test | LINK | 0.442829 | 2.613714 | 2.201732 | — | — | — |
| system_timer_select.test | LINK | 0.449472 | 2.575614 | 2.116565 | — | — | — |
| system_context.test | LINK | 0.195370 | 0.440795 | 0.476297 | — | — | — |
| system_context_select.test | LINK | 0.201366 | 0.467252 | 0.605581 | — | — | — |
| system_executor.test | LINK | 0.258742 | 1.474724 | 0.978235 | — | — | — |
| system_executor_select.test | LINK | 0.268323 | 1.448957 | 1.079971 | — | — | — |
| this_coro.test | LINK | 0.072256 | 0.163422 | 0.187250 | — | — | — |
| this_coro_select.test | LINK | 0.072908 | 0.166116 | 0.186893 | — | — | — |
| thread_pool.test | RUN | 0.312003 | 1.900256 | 1.259413 | 0.001611 | 0.001750 | 0.001671 |
| thread_pool_select.test | RUN | 0.317214 | 1.925441 | 1.362450 | 0.001694 | 0.001712 | 0.001595 |
| time_traits.test | LINK | 0.165305 | 0.339323 | 0.385651 | — | — | — |
| time_traits_select.test | LINK | 0.164137 | 0.493824 | 0.383504 | — | — | — |
| ts_buffer.test | LINK | 0.156586 | 0.572514 | 0.406994 | — | — | — |
| ts_buffer_select.test | LINK | 0.160193 | 0.572529 | 0.404302 | — | — | — |
| ts_executor.test | LINK | 0.224722 | 0.800432 | 0.640736 | — | — | — |
| ts_executor_select.test | LINK | 0.236944 | 0.847259 | 0.784185 | — | — | — |
| ts_internet.test | LINK | 0.245562 | 0.876661 | 1.106495 | — | — | — |
| ts_internet_select.test | LINK | 0.253138 | 0.900662 | 1.286489 | — | — | — |
| ts_io_context.test | LINK | 0.199341 | 0.667875 | 0.560509 | — | — | — |
| ts_io_context_select.test | LINK | 0.210288 | 0.707570 | 0.960394 | — | — | — |
| ts_net.test | LINK | 0.295812 | 1.035126 | 1.564333 | — | — | — |
| ts_net_select.test | LINK | 0.299157 | 1.073831 | 1.585363 | — | — | — |
| ts_netfwd.test | LINK | 0.295465 | 1.038085 | 1.562488 | — | — | — |
| ts_netfwd_select.test | LINK | 0.301101 | 1.076137 | 1.596722 | — | — | — |
| ts_socket.test | LINK | 0.248212 | 0.822687 | 1.181394 | — | — | — |
| ts_socket_select.test | LINK | 0.251190 | 0.849141 | 1.202531 | — | — | — |
| ts_timer.test | LINK | 0.214552 | 0.728925 | 1.033230 | — | — | — |
| ts_timer_select.test | LINK | 0.220295 | 0.751261 | 1.064365 | — | — | — |
| use_awaitable.test | LINK | 0.072397 | 0.241024 | 0.288781 | — | — | — |
| use_awaitable_select.test | LINK | 0.073231 | 0.247943 | 0.292346 | — | — | — |
| wait_traits.test | LINK | 0.071760 | 0.240119 | 0.296845 | — | — | — |
| wait_traits_select.test | LINK | 0.072860 | 0.239505 | 0.283040 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.073306 | 0.239905 | 0.292599 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.073992 | 0.244451 | 0.293224 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.072531 | 0.240893 | 0.284611 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.072930 | 0.243584 | 0.293668 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.071699 | 0.238965 | 0.289749 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.073415 | 0.245679 | 0.295321 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.072646 | 0.243134 | 0.289510 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.074082 | 0.238273 | 0.291585 | — | — | — |
| windows_object_handle.test | LINK | 0.200076 | 0.668269 | 0.785037 | — | — | — |
| windows_object_handle_select.test | LINK | 0.218249 | 0.711711 | 0.996398 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.208199 | 0.714590 | 0.865687 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.218202 | 0.763261 | 1.069233 | — | — | — |
| windows_random_access_handle.test | LINK | 0.200902 | 0.676157 | 0.790279 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.211301 | 0.718878 | 0.981842 | — | — | — |
| windows_stream_handle.test | LINK | 0.202210 | 0.670313 | 0.787879 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.211411 | 0.726601 | 0.977535 | — | — | — |
| writable_pipe.test | LINK | 0.369672 | 3.003480 | 2.486989 | — | — | — |
| writable_pipe_select.test | LINK | 0.428210 | 3.133863 | 2.624863 | — | — | — |
| write.test | RUN | 1.655539 | 15.826827 | 13.950806 | 0.002020 | 0.001978 | 0.002032 |
| write_select.test | RUN | 1.668611 | 15.963550 | 14.145288 | 0.001958 | 0.002090 | 0.002110 |
| write_at.test | RUN | 1.717078 | 21.440104 | 17.813574 | 0.002095 | 0.002157 | 0.002052 |
| write_at_select.test | RUN | 1.728057 | 21.378536 | 18.053491 | 0.002266 | 0.002392 | 0.001990 |
| any_executor.test | RUN | 0.684317 | 6.899555 | 5.930011 | 0.002059 | 0.002207 | 0.001678 |
| blocking.test | RUN | 1.523990 | 9.162655 | 11.691731 | 0.003555 | 0.003578 | 0.003531 |
| blocking_adaptation.test | RUN | 0.765366 | 3.861451 | 5.148542 | 0.001955 | 0.002318 | 0.002229 |
| context_as.test | RUN | 0.436992 | 2.726099 | 1.759371 | 0.001460 | 0.001674 | 0.001396 |
| executor.test | RUN | 0.114507 | 0.255515 | 0.306746 | 0.001322 | 0.001438 | 0.001116 |
| inline_exception_handling.test | RUN | 1.512897 | 8.548930 | 11.692852 | 0.003386 | 0.002466 | 0.002438 |
| invocable_archetype.test | RUN | 0.111427 | 0.252046 | 0.297957 | 0.001390 | 0.001502 | 0.001314 |
| mapping.test | RUN | 1.534988 | 8.218399 | 11.066994 | 0.002408 | 0.002508 | 0.002550 |
| outstanding_work.test | RUN | 0.703615 | 3.624212 | 4.891777 | 0.002190 | 0.002106 | 0.002304 |
| prefer_only.test | RUN | 0.224965 | 1.487551 | 1.105176 | 0.001616 | 0.001647 | 0.001209 |
| relationship.test | RUN | 0.457389 | 3.520646 | 5.087656 | 0.001531 | 0.002317 | 0.002150 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.022× | 1.028×, 1.016× | 0.997× |
| clang | 1.003× | 1.000×, 1.005× | 1.013× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 2 | 0.001212s | 0.001286s | 0.001279s | byte equality observed |
| any_completion_executor_select.test | 7 | 0.001186s | 0.001215s | 0.001218s | byte equality observed |
| any_completion_handler.test | 10 | 0.000993s | 0.001015s | 0.000991s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001014s | 0.001007s | 0.000998s | byte equality observed |
| any_io_executor.test | 5 | 0.001178s | 0.001186s | 0.001212s | byte equality observed |
| any_io_executor_select.test | 5 | 0.001198s | 0.001164s | 0.001203s | byte equality observed |
| append.test | 10 | 0.000967s | 0.000976s | 0.000973s | byte equality observed |
| append_select.test | 10 | 0.000953s | 0.000960s | 0.000950s | byte equality observed |
| as_tuple.test | 10 | 0.001013s | 0.001020s | 0.001027s | byte equality observed |
| as_tuple_select.test | 10 | 0.000946s | 0.000979s | 0.000968s | byte equality observed |
| bind_allocator.test | 1 | 0.001447s | 0.001423s | 0.001517s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001112s | 0.001125s | 0.001240s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000880s | 0.000895s | 0.000912s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000775s | 0.000800s | 0.000800s | byte equality observed |
| bind_executor.test | 1 | 0.001463s | 0.001484s | 0.001559s | byte equality observed |
| bind_executor_select.test | 1 | 0.001707s | 0.001719s | 0.001822s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000896s | 0.000942s | 0.000887s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000844s | 0.000887s | 0.000851s | byte equality observed |
| buffer.test | 10 | 0.000815s | 0.000838s | 0.000864s | byte equality observed |
| buffer_select.test | 10 | 0.000818s | 0.000817s | 0.000813s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001010s | 0.001023s | 0.001034s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.000977s | 0.000974s | 0.001002s | byte equality observed |
| buffered_stream.test | 10 | 0.001003s | 0.001024s | 0.000987s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000968s | 0.001005s | 0.000993s | byte equality observed |
| buffered_write_stream.test | 10 | 0.000969s | 0.001009s | 0.001020s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000969s | 0.001007s | 0.000984s | byte equality observed |
| buffers_iterator.test | 10 | 0.000788s | 0.000789s | 0.000826s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000752s | 0.000764s | 0.000760s | byte equality observed |
| cancel_after.test | 1 | 0.003261s | 0.003013s | 0.003657s | byte equality observed |
| cancel_after_select.test | 1 | 0.002708s | 0.002563s | 0.003059s | byte equality observed |
| cancel_at.test | 1 | 0.003381s | 0.003323s | 0.003710s | byte equality observed |
| cancel_at_select.test | 1 | 0.003273s | 0.003128s | 0.003700s | byte equality observed |
| co_composed.test | 10 | 0.000837s | 0.000847s | 0.000829s | byte equality observed |
| co_composed_select.test | 10 | 0.000762s | 0.000797s | 0.000790s | byte equality observed |
| compose.test | 1 | 0.001479s | 0.001502s | 0.001631s | byte equality observed |
| compose_select.test | 1 | 0.001246s | 0.001192s | 0.001293s | byte equality observed |
| composed.test | 1 | 0.001820s | 0.001738s | 0.001951s | byte equality observed |
| composed_select.test | 1 | 0.001394s | 0.001374s | 0.001450s | byte equality observed |
| config.test | 10 | 0.000887s | 0.000914s | 0.000886s | byte equality observed |
| config_select.test | 10 | 0.000875s | 0.000873s | 0.000877s | byte equality observed |
| connect_pipe.test | 10 | 0.000890s | 0.000859s | 0.000887s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000860s | 0.000844s | 0.000869s | byte equality observed |
| consign.test | 10 | 0.000857s | 0.000852s | 0.000869s | byte equality observed |
| consign_select.test | 10 | 0.000809s | 0.000814s | 0.000813s | byte equality observed |
| deadline_timer.test | 1 | 0.002266s | 0.002199s | 0.002409s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001963s | 0.001904s | 0.002148s | byte equality observed |
| deferred.test | 10 | 0.000811s | 0.000818s | 0.000820s | byte equality observed |
| deferred_select.test | 10 | 0.000736s | 0.000757s | 0.000743s | byte equality observed |
| disposition.test | 10 | 0.000781s | 0.000769s | 0.000795s | byte equality observed |
| disposition_select.test | 10 | 0.000770s | 0.000782s | 0.000782s | byte equality observed |
| error.test | 10 | 0.000735s | 0.000761s | 0.000746s | byte equality observed |
| error_select.test | 10 | 0.000743s | 0.000752s | 0.000758s | byte equality observed |
| inline_executor.test | 10 | 0.000748s | 0.000766s | 0.000757s | byte equality observed |
| inline_executor_select.test | 10 | 0.000761s | 0.000747s | 0.000747s | byte equality observed |
| inline_or_executor.test | 10 | 0.000766s | 0.000768s | 0.000750s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000754s | 0.000775s | 0.000768s | byte equality observed |
| io_context.test | 1 | 0.001810s | 0.001769s | 0.001876s | byte equality observed |
| io_context_select.test | 1 | 0.002098s | 0.002046s | 0.002278s | byte equality observed |
| io_context_strand.test | 1 | 0.002147s | 0.002085s | 0.002246s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001756s | 0.001739s | 0.001923s | byte equality observed |
| ip_host_name.test | 10 | 0.000836s | 0.000840s | 0.000833s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000739s | 0.000756s | 0.000738s | byte equality observed |
| ip_icmp.test | 10 | 0.000781s | 0.000781s | 0.000741s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000770s | 0.000775s | 0.000730s | byte equality observed |
| ip_multicast.test | 10 | 0.000842s | 0.000833s | 0.000832s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000822s | 0.000813s | 0.000815s | byte equality observed |
| ip_tcp.test | 10 | 0.001040s | 0.001032s | 0.001046s | byte equality observed |
| ip_tcp_select.test | 10 | 0.000996s | 0.000988s | 0.000996s | byte equality observed |
| ip_udp.test | 10 | 0.000838s | 0.000839s | 0.000827s | byte equality observed |
| ip_udp_select.test | 10 | 0.000834s | 0.000833s | 0.000826s | byte equality observed |
| ip_unicast.test | 10 | 0.000799s | 0.000807s | 0.000808s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000793s | 0.000794s | 0.000790s | byte equality observed |
| ip_v6_only.test | 10 | 0.000806s | 0.000806s | 0.000789s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000794s | 0.000800s | 0.000780s | byte equality observed |
| is_read_buffered.test | 10 | 0.000731s | 0.000737s | 0.000726s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000742s | 0.000737s | 0.000737s | byte equality observed |
| is_write_buffered.test | 10 | 0.000742s | 0.000736s | 0.000739s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000740s | 0.000740s | 0.000735s | byte equality observed |
| prepend.test | 10 | 0.000794s | 0.000801s | 0.000787s | byte equality observed |
| prepend_select.test | 10 | 0.000780s | 0.000797s | 0.000770s | byte equality observed |
| read.test | 10 | 0.001085s | 0.001163s | 0.001074s | byte equality observed |
| read_at.test | 10 | 0.001305s | 0.001438s | 0.001311s | byte equality observed |
| read_at_select.test | 10 | 0.001299s | 0.001441s | 0.001292s | byte equality observed |
| read_select.test | 10 | 0.001090s | 0.001146s | 0.001062s | byte equality observed |
| read_until.test | 10 | 0.000901s | 0.000938s | 0.000884s | byte equality observed |
| read_until_select.test | 10 | 0.000896s | 0.000955s | 0.000866s | byte equality observed |
| recycling_allocator.test | 10 | 0.000751s | 0.000808s | 0.000744s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000786s | 0.000773s | 0.000754s | byte equality observed |
| signal_set.test | 10 | 0.000827s | 0.000807s | 0.000772s | byte equality observed |
| signal_set_select.test | 10 | 0.000817s | 0.000807s | 0.000828s | byte equality observed |
| socket_base.test | 10 | 0.000890s | 0.000885s | 0.000925s | byte equality observed |
| socket_base_select.test | 10 | 0.000884s | 0.000874s | 0.000897s | byte equality observed |
| spawn.test | 10 | 0.000977s | 0.000951s | 0.000974s | byte equality observed |
| spawn_select.test | 10 | 0.000955s | 0.000955s | 0.000951s | byte equality observed |
| static_thread_pool.test | 10 | 0.000827s | 0.000793s | 0.000800s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000758s | 0.000782s | 0.000793s | byte equality observed |
| strand.test | 1 | 0.001789s | 0.001624s | 0.001792s | byte equality observed |
| strand_select.test | 1 | 0.001400s | 0.001408s | 0.001459s | byte equality observed |
| streambuf.test | 10 | 0.000871s | 0.000880s | 0.000881s | byte equality observed |
| streambuf_select.test | 10 | 0.000827s | 0.000830s | 0.000854s | byte equality observed |
| thread_pool.test | 10 | 0.001555s | 0.001519s | 0.001587s | byte equality observed |
| thread_pool_select.test | 10 | 0.001532s | 0.001543s | 0.001510s | byte equality observed |
| write.test | 10 | 0.001194s | 0.001175s | 0.001195s | byte equality observed |
| write_at.test | 10 | 0.001284s | 0.001296s | 0.001284s | byte equality observed |
| write_at_select.test | 10 | 0.001311s | 0.001285s | 0.001264s | byte equality observed |
| write_select.test | 10 | 0.001182s | 0.001135s | 0.001143s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
