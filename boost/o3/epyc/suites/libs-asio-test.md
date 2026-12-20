# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.878136 | 5.104036 | 5.444852 | 0.003018 | 0.002698 | 0.002892 |
| any_completion_executor_select.test | RUN | 0.940968 | 5.091566 | 5.701494 | 0.002666 | 0.002434 | 0.002805 |
| any_completion_handler.test | RUN | 1.007109 | 4.602522 | 4.996904 | 0.002147 | 0.002310 | 0.002290 |
| any_completion_handler_select.test | RUN | 1.033618 | 4.507403 | 5.456248 | 0.002020 | 0.002092 | 0.002311 |
| any_io_executor.test | RUN | 0.928116 | 5.440437 | 5.728723 | 0.002540 | 0.002718 | 0.002887 |
| any_io_executor_select.test | RUN | 0.951705 | 5.373731 | 6.150744 | 0.002492 | 0.002598 | 0.002801 |
| append.test | RUN | 0.871265 | 4.257694 | 4.528916 | 0.002193 | 0.002162 | 0.002068 |
| append_select.test | RUN | 0.856604 | 4.369134 | 4.468485 | 0.002158 | 0.002031 | 0.002316 |
| as_tuple.test | RUN | 1.082812 | 5.151268 | 5.933096 | 0.002082 | 0.002290 | 0.002096 |
| as_tuple_select.test | RUN | 1.114884 | 5.136442 | 5.963734 | 0.001758 | 0.002299 | 0.001936 |
| associated_allocator.test | LINK | 0.256574 | 0.469214 | 0.737765 | — | — | — |
| associated_allocator_select.test | LINK | 0.243366 | 0.465133 | 0.752522 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.256771 | 0.503924 | 0.800911 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.245802 | 0.528416 | 0.822670 | — | — | — |
| associated_executor.test | LINK | 0.383020 | 0.918669 | 1.289383 | — | — | — |
| associated_executor_select.test | LINK | 0.376086 | 0.869314 | 1.225825 | — | — | — |
| associated_immediate_executor.test | LINK | 0.343744 | 0.831255 | 1.148430 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.358726 | 0.790154 | 1.130743 | — | — | — |
| associator.test | LINK | 0.197136 | 0.404931 | 0.622330 | — | — | — |
| associator_select.test | LINK | 0.196199 | 0.390295 | 0.555717 | — | — | — |
| awaitable.test | LINK | 0.189280 | 0.391394 | 0.580287 | — | — | — |
| awaitable_select.test | LINK | 0.195952 | 0.392345 | 0.557492 | — | — | — |
| basic_datagram_socket.test | LINK | 0.583406 | 1.214446 | 2.359626 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.585812 | 1.239822 | 2.361560 | — | — | — |
| basic_deadline_timer.test | LINK | 0.690658 | 1.445586 | 2.737164 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.709668 | 1.497049 | 2.787570 | — | — | — |
| basic_file.test | LINK | 0.196264 | 0.411952 | 0.601158 | — | — | — |
| basic_file_select.test | LINK | 0.195380 | 0.379866 | 0.593791 | — | — | — |
| basic_random_access_file.test | LINK | 0.191605 | 0.382724 | 0.570344 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.196050 | 0.380103 | 0.592947 | — | — | — |
| basic_raw_socket.test | LINK | 0.586890 | 1.238102 | 2.369224 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.611021 | 1.254009 | 2.349309 | — | — | — |
| basic_readable_pipe.test | LINK | 0.555034 | 1.196474 | 2.006938 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.604468 | 1.255957 | 2.494492 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.578376 | 1.216993 | 2.358764 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.602227 | 1.255361 | 2.417117 | — | — | — |
| basic_signal_set.test | LINK | 0.545590 | 1.149316 | 1.796185 | — | — | — |
| basic_signal_set_select.test | LINK | 0.569552 | 1.221107 | 2.226592 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.582773 | 1.224756 | 2.392164 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.598109 | 1.257674 | 2.401846 | — | — | — |
| basic_stream_file.test | LINK | 0.191751 | 0.401943 | 0.575797 | — | — | — |
| basic_stream_file_select.test | LINK | 0.211433 | 0.390736 | 0.559974 | — | — | — |
| basic_stream_socket.test | LINK | 0.574574 | 1.221748 | 2.364392 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.592458 | 1.246916 | 2.403666 | — | — | — |
| basic_streambuf.test | LINK | 0.288598 | 0.588273 | 0.868526 | — | — | — |
| basic_streambuf_select.test | LINK | 0.300194 | 0.595398 | 0.852666 | — | — | — |
| basic_waitable_timer.test | LINK | 0.543206 | 1.153221 | 2.153588 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.562216 | 1.185572 | 2.263390 | — | — | — |
| basic_writable_pipe.test | LINK | 0.562616 | 1.171161 | 1.991506 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.600876 | 1.256681 | 2.487735 | — | — | — |
| bind_allocator.test | RUN | 0.909485 | 4.366181 | 4.806830 | 0.002548 | 0.002490 | 0.002329 |
| bind_allocator_select.test | RUN | 0.927566 | 4.352988 | 4.781854 | 0.002318 | 0.002301 | 0.001937 |
| bind_cancellation_slot.test | RUN | 0.920016 | 4.348715 | 4.862566 | 0.001719 | 0.001719 | 0.001698 |
| bind_cancellation_slot_select.test | RUN | 0.886443 | 4.384085 | 4.531085 | 0.001653 | 0.001674 | 0.001536 |
| bind_executor.test | RUN | 0.586405 | 2.878680 | 3.069727 | 0.002171 | 0.002665 | 0.002941 |
| bind_executor_select.test | RUN | 0.582711 | 3.119967 | 3.150377 | 0.002137 | 0.002701 | 0.002151 |
| bind_immediate_executor.test | RUN | 0.443458 | 2.587873 | 2.235495 | 0.001672 | 0.001547 | 0.001534 |
| bind_immediate_executor_select.test | RUN | 0.448718 | 2.375246 | 2.459432 | 0.001550 | 0.001626 | 0.001503 |
| buffer.test | RUN | 0.265270 | 1.009082 | 1.173290 | 0.001598 | 0.001558 | 0.001538 |
| buffer_select.test | RUN | 0.266950 | 1.034701 | 1.166986 | 0.001469 | 0.001562 | 0.001473 |
| buffer_registration.test | LINK | 0.213301 | 0.520009 | 0.675008 | — | — | — |
| buffer_registration_select.test | LINK | 0.212224 | 0.519818 | 0.666639 | — | — | — |
| buffered_read_stream.test | RUN | 0.918210 | 6.781541 | 7.280036 | 0.002008 | 0.002484 | 0.002766 |
| buffered_read_stream_select.test | RUN | 0.930489 | 7.125888 | 7.569725 | 0.001832 | 0.002724 | 0.002670 |
| buffered_stream.test | RUN | 1.727202 | 10.138279 | 11.412637 | 0.002752 | 0.002562 | 0.002354 |
| buffered_stream_select.test | RUN | 1.777263 | 10.184555 | 11.250158 | 0.002509 | 0.002780 | 0.002232 |
| buffered_write_stream.test | RUN | 1.688792 | 8.804899 | 9.753757 | 0.002545 | 0.002654 | 0.002469 |
| buffered_write_stream_select.test | RUN | 1.705964 | 8.912133 | 9.359019 | 0.002588 | 0.002760 | 0.002237 |
| buffers_iterator.test | RUN | 0.377156 | 0.888946 | 1.694287 | 0.002049 | 0.002154 | 0.001897 |
| buffers_iterator_select.test | RUN | 0.385377 | 0.886425 | 1.673454 | 0.002089 | 0.002056 | 0.001627 |
| cancel_after.test | RUN | 1.370239 | 6.926343 | 7.344268 | 0.004087 | 0.004399 | 0.004306 |
| cancel_after_select.test | RUN | 1.368278 | 6.831069 | 7.399695 | 0.003646 | 0.003854 | 0.004343 |
| cancel_at.test | RUN | 1.304625 | 5.873543 | 6.354847 | 0.003840 | 0.003808 | 0.004057 |
| cancel_at_select.test | RUN | 1.311976 | 5.654648 | 6.284227 | 0.003612 | 0.003630 | 0.003685 |
| cancellation_signal.test | LINK | 0.153775 | 0.306770 | 0.435883 | — | — | — |
| cancellation_signal_select.test | LINK | 0.212153 | 0.335630 | 0.432087 | — | — | — |
| cancellation_state.test | LINK | 0.249621 | 0.336439 | 0.434457 | — | — | — |
| cancellation_state_select.test | LINK | 0.243906 | 0.318589 | 0.434331 | — | — | — |
| cancellation_type.test | LINK | 0.192772 | 0.243899 | 0.344943 | — | — | — |
| cancellation_type_select.test | LINK | 0.194537 | 0.244827 | 0.334894 | — | — | — |
| co_composed.test | RUN | 0.193738 | 0.246832 | 0.585844 | 0.001798 | 0.001520 | 0.001859 |
| co_composed_select.test | RUN | 0.197270 | 0.249717 | 0.600680 | 0.002002 | 0.001540 | 0.001756 |
| co_spawn.test | LINK | 0.202926 | 0.251854 | 0.590855 | — | — | — |
| co_spawn_select.test | LINK | 0.199635 | 0.256876 | 0.600568 | — | — | — |
| completion_condition.test | LINK | 0.250713 | 0.416062 | 0.813998 | — | — | — |
| completion_condition_select.test | LINK | 0.244527 | 0.540904 | 0.827490 | — | — | — |
| compose.test | RUN | 1.116686 | 5.441349 | 6.127196 | 0.002714 | 0.002604 | 0.002755 |
| compose_select.test | RUN | 1.140699 | 5.326521 | 6.041432 | 0.002092 | 0.002415 | 0.002656 |
| composed.test | RUN | 1.096986 | 5.336508 | 5.801634 | 0.002220 | 0.002072 | 0.002022 |
| composed_select.test | RUN | 1.059847 | 5.291243 | 5.795344 | 0.002140 | 0.002148 | 0.002328 |
| config.test | RUN | 0.457002 | 3.425893 | 2.529869 | 0.002182 | 0.002184 | 0.002146 |
| config_select.test | RUN | 0.657331 | 3.660260 | 3.000191 | 0.002216 | 0.002122 | 0.002164 |
| connect.test | LINK | 1.725061 | 11.331489 | 12.183399 | — | — | — |
| connect_select.test | LINK | 1.775033 | 11.391203 | 12.179921 | — | — | — |
| connect_pipe.test | RUN | 0.979010 | 4.313537 | 4.760130 | 0.002302 | 0.002213 | 0.002127 |
| connect_pipe_select.test | RUN | 0.981808 | 4.441028 | 5.105816 | 0.001858 | 0.002133 | 0.002181 |
| consign.test | RUN | 0.830067 | 4.165148 | 4.414666 | 0.002196 | 0.002156 | 0.002196 |
| consign_select.test | RUN | 0.864755 | 4.240287 | 4.424980 | 0.001970 | 0.002281 | 0.002065 |
| coroutine.test | LINK | 0.198379 | 0.463955 | 0.625579 | — | — | — |
| coroutine_select.test | LINK | 0.204186 | 0.450183 | 0.614273 | — | — | — |
| deadline_timer.test | RUN | 1.193563 | 5.532634 | 6.198171 | 0.003630 | 0.003462 | 0.003637 |
| deadline_timer_select.test | RUN | 1.211406 | 5.457367 | 6.187736 | 0.003213 | 0.003201 | 0.003090 |
| deferred.test | RUN | 0.209798 | 0.402227 | 0.614895 | 0.001920 | 0.002076 | 0.002020 |
| deferred_select.test | RUN | 0.214405 | 0.431126 | 0.614279 | 0.001932 | 0.002191 | 0.002092 |
| detached.test | LINK | 0.239384 | 0.482450 | 0.691148 | — | — | — |
| detached_select.test | LINK | 0.236677 | 0.482722 | 0.691302 | — | — | — |
| disposition.test | RUN | 0.266943 | 1.095345 | 1.229861 | 0.001694 | 0.002156 | 0.002208 |
| disposition_select.test | RUN | 0.201137 | 1.089066 | 1.239785 | 0.001543 | 0.002110 | 0.002238 |
| error.test | RUN | 0.189379 | 1.071632 | 1.113490 | 0.001580 | 0.002002 | 0.002114 |
| error_select.test | RUN | 0.186287 | 1.049909 | 1.087333 | 0.001520 | 0.002095 | 0.002156 |
| file_base.test | LINK | 0.235799 | 0.887726 | 1.252671 | — | — | — |
| file_base_select.test | LINK | 0.234135 | 0.869587 | 1.158246 | — | — | — |
| fwd_first.test | LINK | 0.532133 | 1.311349 | 2.081077 | — | — | — |
| fwd_last.test | LINK | 0.534013 | 1.192494 | 2.090053 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.211089 | 0.501003 | 0.768475 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.200041 | 0.498450 | 0.773577 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.787711 | 4.108351 | 3.977579 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.765624 | 4.252440 | 3.938870 | — | — | — |
| generic_raw_protocol.test | LINK | 0.795287 | 4.135688 | 3.971685 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.795810 | 4.235636 | 3.946526 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.721062 | 3.516130 | 3.411466 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.708250 | 3.610673 | 3.393814 | — | — | — |
| generic_stream_protocol.test | LINK | 0.748962 | 3.817085 | 3.621766 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.743279 | 3.897571 | 3.714210 | — | — | — |
| high_resolution_timer.test | LINK | 0.339004 | 0.743621 | 1.196483 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.349884 | 0.756928 | 1.227267 | — | — | — |
| immediate.test | LINK | 0.240235 | 0.558835 | 0.740604 | — | — | — |
| immediate_select.test | LINK | 0.235684 | 0.556586 | 0.745115 | — | — | — |
| inline_executor.test | RUN | 0.290814 | 0.857408 | 1.090106 | 0.001593 | 0.001566 | 0.001478 |
| inline_executor_select.test | RUN | 0.292825 | 0.849659 | 1.102791 | 0.001587 | 0.001526 | 0.001498 |
| inline_or_executor.test | RUN | 0.462317 | 2.488305 | 2.041363 | 0.001636 | 0.001587 | 0.001518 |
| inline_or_executor_select.test | RUN | 0.466809 | 2.571030 | 2.258829 | 0.001540 | 0.001579 | 0.001564 |
| io_context.test | RUN | 0.644251 | 3.727340 | 3.562058 | 0.002542 | 0.002404 | 0.002652 |
| io_context_select.test | RUN | 0.648032 | 3.674483 | 3.556890 | 0.002277 | 0.002488 | 0.002319 |
| io_context_strand.test | RUN | 0.605137 | 4.423987 | 3.534157 | 0.002518 | 0.002804 | 0.003106 |
| io_context_strand_select.test | RUN | 0.609302 | 4.192374 | 3.759983 | 0.002446 | 0.002699 | 0.002904 |
| ip_address.test | LINK | 0.237443 | 1.219660 | 1.682310 | — | — | — |
| ip_address_select.test | LINK | 0.244456 | 1.218449 | 1.477154 | — | — | — |
| ip_address_v4.test | LINK | 0.246456 | 1.298829 | 1.087358 | — | — | — |
| ip_address_v4_select.test | LINK | 0.251393 | 1.278601 | 1.021946 | — | — | — |
| ip_address_v6.test | LINK | 0.277468 | 1.352770 | 1.245845 | — | — | — |
| ip_address_v6_select.test | LINK | 0.277470 | 1.086366 | 1.264692 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.212959 | 0.533577 | 0.812429 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.216523 | 0.527112 | 0.856115 | — | — | — |
| ip_basic_resolver.test | LINK | 0.345641 | 0.773482 | 1.171597 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.352304 | 0.783598 | 1.252518 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.122470 | 0.257032 | 0.339257 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.120789 | 0.264474 | 0.347974 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.211765 | 0.527551 | 0.797055 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.220197 | 0.512291 | 0.779736 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.205637 | 0.488396 | 0.764050 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.205521 | 0.497934 | 0.771247 | — | — | — |
| ip_host_name.test | RUN | 0.216402 | 0.652234 | 0.983784 | 0.001605 | 0.001572 | 0.002017 |
| ip_host_name_select.test | RUN | 0.221430 | 0.655895 | 1.512699 | 0.001515 | 0.001518 | 0.002202 |
| ip_icmp.test | RUN | 0.962338 | 7.578922 | 8.661795 | 0.001593 | 0.002128 | 0.001795 |
| ip_icmp_select.test | RUN | 0.957833 | 7.974847 | 8.288205 | 0.001660 | 0.001853 | 0.001750 |
| ip_multicast.test | RUN | 0.587224 | 4.595699 | 5.082251 | 0.001594 | 0.002032 | 0.002266 |
| ip_multicast_select.test | RUN | 0.584448 | 4.542323 | 5.053300 | 0.001663 | 0.001984 | 0.002070 |
| ip_resolver_query_base.test | LINK | 0.142366 | 0.427887 | 0.599452 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.139844 | 0.428736 | 0.615058 | — | — | — |
| ip_tcp.test | RUN | 1.391456 | 13.080730 | 13.137171 | 0.002181 | 0.003108 | 0.003231 |
| ip_tcp_select.test | RUN | 1.375259 | 13.651243 | 12.808283 | 0.002560 | 0.003033 | 0.002608 |
| ip_udp.test | RUN | 1.022036 | 9.273514 | 8.955915 | 0.001670 | 0.002301 | 0.002395 |
| ip_udp_select.test | RUN | 1.003599 | 9.540375 | 8.752307 | 0.001678 | 0.002262 | 0.001946 |
| ip_unicast.test | RUN | 0.665973 | 4.158359 | 4.408122 | 0.002442 | 0.002293 | 0.002200 |
| ip_unicast_select.test | RUN | 0.818781 | 4.181868 | 4.424640 | 0.002222 | 0.002305 | 0.002154 |
| ip_v6_only.test | RUN | 0.883344 | 4.343867 | 4.660847 | 0.002308 | 0.002296 | 0.002312 |
| ip_v6_only_select.test | RUN | 0.919583 | 4.461323 | 4.646335 | 0.002222 | 0.002142 | 0.002246 |
| is_read_buffered.test | RUN | 0.658748 | 1.390255 | 2.666016 | 0.001939 | 0.002118 | 0.001871 |
| is_read_buffered_select.test | RUN | 0.672158 | 1.487664 | 2.784166 | 0.002134 | 0.002028 | 0.002178 |
| is_write_buffered.test | RUN | 0.643543 | 1.439004 | 2.519774 | 0.001966 | 0.002092 | 0.001772 |
| is_write_buffered_select.test | RUN | 0.688366 | 1.431023 | 2.665020 | 0.002022 | 0.002149 | 0.002046 |
| local_basic_endpoint.test | LINK | 0.367634 | 0.765951 | 1.464327 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.332241 | 0.776111 | 1.482375 | — | — | — |
| local_connect_pair.test | LINK | 0.846882 | 4.338632 | 4.304587 | — | — | — |
| local_connect_pair_select.test | LINK | 0.849730 | 4.231642 | 4.390099 | — | — | — |
| local_datagram_protocol.test | LINK | 1.100799 | 5.486127 | 5.861507 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.121759 | 5.660813 | 5.772430 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.114547 | 5.428297 | 5.685830 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.092838 | 5.545123 | 5.741507 | — | — | — |
| local_stream_protocol.test | LINK | 1.035721 | 5.214290 | 5.631249 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.061568 | 5.216104 | 5.472737 | — | — | — |
| placeholders.test | LINK | 0.211698 | 0.435506 | 0.673642 | — | — | — |
| placeholders_select.test | LINK | 0.213488 | 0.426686 | 0.654449 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.560868 | 1.162863 | 1.853991 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.584046 | 1.229121 | 2.494727 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.568247 | 1.193617 | 1.869301 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.591093 | 1.234867 | 2.512803 | — | — | — |
| posix_descriptor_base.test | LINK | 0.237234 | 0.453420 | 0.654854 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.237740 | 0.439626 | 0.620160 | — | — | — |
| posix_stream_descriptor.test | LINK | 1.032935 | 5.235791 | 5.480123 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.045639 | 5.241405 | 5.592153 | — | — | — |
| prepend.test | RUN | 0.858317 | 4.256457 | 4.393733 | 0.002036 | 0.002062 | 0.002060 |
| prepend_select.test | RUN | 0.855540 | 4.394027 | 4.446497 | 0.002006 | 0.002067 | 0.002239 |
| random_access_file.test | LINK | 0.514516 | 1.060541 | 1.542650 | — | — | — |
| random_access_file_select.test | LINK | 0.526729 | 1.107899 | 2.007260 | — | — | — |
| read.test | RUN | 2.788812 | 26.177961 | 24.026992 | 0.002786 | 0.002435 | 0.002943 |
| read_select.test | RUN | 2.802259 | 26.012249 | 24.075090 | 0.002847 | 0.002776 | 0.002902 |
| read_at.test | RUN | 2.730879 | 35.529674 | 32.821663 | 0.003584 | 0.003388 | 0.003549 |
| read_at_select.test | RUN | 2.745074 | 35.317371 | 33.646628 | 0.003574 | 0.003700 | 0.003517 |
| read_until.test | RUN | 1.421660 | 10.189201 | 8.788030 | 0.002398 | 0.002188 | 0.002116 |
| read_until_select.test | RUN | 1.448475 | 10.263233 | 8.908926 | 0.002325 | 0.002249 | 0.002506 |
| readable_pipe.test | LINK | 0.865995 | 4.256446 | 4.113193 | — | — | — |
| readable_pipe_select.test | LINK | 0.899501 | 4.443893 | 4.724619 | — | — | — |
| recycling_allocator.test | RUN | 0.279978 | 0.661830 | 0.951396 | 0.001932 | 0.001744 | 0.002088 |
| recycling_allocator_select.test | RUN | 0.288240 | 0.669045 | 0.950748 | 0.002038 | 0.002052 | 0.001906 |
| redirect_disposition.test | LINK | 1.128205 | 5.895626 | 6.560319 | — | — | — |
| redirect_disposition_select.test | LINK | 1.140778 | 5.878922 | 6.674301 | — | — | — |
| redirect_error.test | LINK | 1.035624 | 4.959724 | 5.800757 | — | — | — |
| redirect_error_select.test | LINK | 1.028930 | 4.961259 | 5.892557 | — | — | — |
| registered_buffer.test | LINK | 0.274300 | 0.545880 | 0.834054 | — | — | — |
| registered_buffer_select.test | LINK | 0.284188 | 0.558690 | 0.822643 | — | — | — |
| signal_set.test | RUN | 0.847488 | 4.223669 | 3.870538 | 0.002168 | 0.001856 | 0.001964 |
| signal_set_select.test | RUN | 0.853140 | 4.406500 | 4.578851 | 0.002090 | 0.002104 | 0.002064 |
| signal_set_base.test | LINK | 0.225086 | 0.425485 | 0.646560 | — | — | — |
| signal_set_base_select.test | LINK | 0.250185 | 0.434631 | 0.653005 | — | — | — |
| socket_base.test | RUN | 1.022769 | 6.161039 | 6.371525 | 0.002241 | 0.002242 | 0.002473 |
| socket_base_select.test | RUN | 1.031731 | 6.021606 | 6.256446 | 0.002416 | 0.002176 | 0.002251 |
| spawn.test | RUN | 1.737625 | 9.907777 | 10.429005 | 0.002422 | 0.002383 | 0.002552 |
| spawn_select.test | RUN | 1.740807 | 9.938916 | 10.429071 | 0.002390 | 0.002533 | 0.002587 |
| static_thread_pool.test | RUN | 0.506382 | 1.022775 | 1.501055 | 0.001986 | 0.001975 | 0.002075 |
| static_thread_pool_select.test | RUN | 0.535484 | 1.095709 | 2.027918 | 0.001980 | 0.001976 | 0.002140 |
| steady_timer.test | LINK | 0.549961 | 1.155870 | 2.197549 | — | — | — |
| steady_timer_select.test | LINK | 0.565458 | 1.209003 | 2.090558 | — | — | — |
| strand.test | RUN | 1.099708 | 5.800690 | 6.326100 | 0.002882 | 0.002914 | 0.003040 |
| strand_select.test | RUN | 1.128945 | 5.760259 | 6.329099 | 0.002814 | 0.002320 | 0.003142 |
| stream_file.test | LINK | 0.545548 | 1.071722 | 1.597542 | — | — | — |
| stream_file_select.test | LINK | 0.561614 | 1.149273 | 2.119797 | — | — | — |
| streambuf.test | RUN | 0.297932 | 0.859282 | 1.124443 | 0.001431 | 0.001924 | 0.002060 |
| streambuf_select.test | RUN | 0.203286 | 0.846236 | 1.063106 | 0.001488 | 0.001532 | 0.001455 |
| system_timer.test | LINK | 0.658057 | 3.486141 | 3.882401 | — | — | — |
| system_timer_select.test | LINK | 0.677220 | 3.412639 | 3.474537 | — | — | — |
| system_context.test | LINK | 0.305892 | 0.650117 | 0.866224 | — | — | — |
| system_context_select.test | LINK | 0.319224 | 0.696545 | 1.111321 | — | — | — |
| system_executor.test | LINK | 0.396490 | 2.000710 | 1.592155 | — | — | — |
| system_executor_select.test | LINK | 0.416830 | 1.981613 | 1.837872 | — | — | — |
| this_coro.test | LINK | 0.121747 | 0.255741 | 0.335409 | — | — | — |
| this_coro_select.test | LINK | 0.120198 | 0.248436 | 0.347401 | — | — | — |
| thread_pool.test | RUN | 0.477784 | 3.337003 | 2.639316 | 0.003078 | 0.003384 | 0.003522 |
| thread_pool_select.test | RUN | 0.495720 | 3.602678 | 2.784443 | 0.003049 | 0.004005 | 0.003490 |
| time_traits.test | LINK | 0.266781 | 0.842128 | 1.299778 | — | — | — |
| time_traits_select.test | LINK | 0.268998 | 0.845817 | 1.269266 | — | — | — |
| ts_buffer.test | LINK | 0.253328 | 0.905335 | 1.320109 | — | — | — |
| ts_buffer_select.test | LINK | 0.251740 | 0.889244 | 1.339684 | — | — | — |
| ts_executor.test | LINK | 0.362891 | 1.226942 | 1.971945 | — | — | — |
| ts_executor_select.test | LINK | 0.376178 | 1.312157 | 2.488710 | — | — | — |
| ts_internet.test | LINK | 0.390929 | 1.387768 | 2.563024 | — | — | — |
| ts_internet_select.test | LINK | 0.408186 | 1.404580 | 2.682474 | — | — | — |
| ts_io_context.test | LINK | 0.308794 | 1.061262 | 1.559132 | — | — | — |
| ts_io_context_select.test | LINK | 0.330568 | 1.097963 | 2.023992 | — | — | — |
| ts_net.test | LINK | 0.459321 | 1.667470 | 3.244279 | — | — | — |
| ts_net_select.test | LINK | 0.479833 | 1.663908 | 3.288818 | — | — | — |
| ts_netfwd.test | LINK | 0.468470 | 1.654365 | 3.199201 | — | — | — |
| ts_netfwd_select.test | LINK | 0.474946 | 1.699452 | 3.285972 | — | — | — |
| ts_socket.test | LINK | 0.382932 | 1.325777 | 2.522262 | — | — | — |
| ts_socket_select.test | LINK | 0.394862 | 1.316239 | 2.569535 | — | — | — |
| ts_timer.test | LINK | 0.339187 | 1.171245 | 2.199030 | — | — | — |
| ts_timer_select.test | LINK | 0.347573 | 1.166601 | 2.191513 | — | — | — |
| use_awaitable.test | LINK | 0.128851 | 0.410627 | 0.584053 | — | — | — |
| use_awaitable_select.test | LINK | 0.188865 | 0.391957 | 0.592246 | — | — | — |
| wait_traits.test | LINK | 0.193900 | 0.389992 | 0.597601 | — | — | — |
| wait_traits_select.test | LINK | 0.198008 | 0.403474 | 0.595208 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.189711 | 0.384040 | 0.592572 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.192709 | 0.397270 | 0.586331 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.194492 | 0.400680 | 0.585251 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.183105 | 0.387572 | 0.593931 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.194854 | 0.393901 | 0.592923 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.196436 | 0.389672 | 0.600776 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.197890 | 0.402352 | 0.592287 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.192589 | 0.380865 | 0.603781 | — | — | — |
| windows_object_handle.test | LINK | 0.525579 | 1.062635 | 1.562880 | — | — | — |
| windows_object_handle_select.test | LINK | 0.527569 | 1.152830 | 2.058899 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.546572 | 1.100380 | 1.685027 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.560328 | 1.201576 | 2.230043 | — | — | — |
| windows_random_access_handle.test | LINK | 0.518497 | 1.060101 | 1.497884 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.545043 | 1.101822 | 2.111700 | — | — | — |
| windows_stream_handle.test | LINK | 0.527108 | 1.091319 | 1.522669 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.541528 | 1.151759 | 2.104235 | — | — | — |
| writable_pipe.test | LINK | 0.907394 | 4.252706 | 4.468191 | — | — | — |
| writable_pipe_select.test | LINK | 0.931564 | 4.423871 | 4.836028 | — | — | — |
| write.test | RUN | 2.730720 | 21.874785 | 23.727904 | 0.002591 | 0.002883 | 0.002572 |
| write_select.test | RUN | 2.729885 | 21.954795 | 23.963024 | 0.002746 | 0.003137 | 0.002997 |
| write_at.test | RUN | 2.802575 | 30.604691 | 29.707619 | 0.003163 | 0.003192 | 0.002871 |
| write_at_select.test | RUN | 2.830116 | 30.401954 | 30.630861 | 0.003289 | 0.002816 | 0.003429 |
| any_executor.test | RUN | 1.098836 | 10.846771 | 10.282285 | 0.002986 | 0.002802 | 0.003060 |
| blocking.test | RUN | 2.860760 | 12.637246 | 20.614851 | 0.008998 | 0.008956 | 0.009172 |
| blocking_adaptation.test | RUN | 1.457584 | 5.628071 | 9.456429 | 0.004367 | 0.005062 | 0.004898 |
| context_as.test | RUN | 0.754066 | 3.931338 | 3.153110 | 0.002155 | 0.002076 | 0.002137 |
| executor.test | RUN | 0.215132 | 0.428379 | 0.624061 | 0.002155 | 0.002096 | 0.002058 |
| inline_exception_handling.test | RUN | 2.614528 | 11.973282 | 20.320053 | 0.005845 | 0.005824 | 0.005792 |
| invocable_archetype.test | RUN | 0.196081 | 0.388911 | 0.603839 | 0.002030 | 0.002087 | 0.001477 |
| mapping.test | RUN | 2.681217 | 11.964116 | 19.962886 | 0.006181 | 0.006158 | 0.005958 |
| outstanding_work.test | RUN | 1.367146 | 5.152219 | 9.119468 | 0.004760 | 0.004755 | 0.004793 |
| prefer_only.test | RUN | 0.422182 | 2.188663 | 2.127843 | 0.002105 | 0.002160 | 0.002136 |
| relationship.test | RUN | 1.140305 | 5.150302 | 7.465767 | 0.003378 | 0.003345 | 0.004751 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.008×, 1.003× | 1.005× |
| clang | 0.980× | 0.986×, 0.975× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 2 | 0.001998s | 0.002014s | 0.001989s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001961s | 0.001956s | 0.001955s | byte equality observed |
| any_completion_handler.test | 8 | 0.001516s | 0.001559s | 0.001528s | byte equality observed |
| any_completion_handler_select.test | 9 | 0.001544s | 0.001539s | 0.001529s | byte equality observed |
| any_io_executor.test | 6 | 0.001916s | 0.001952s | 0.001949s | byte equality observed |
| any_io_executor_select.test | 3 | 0.001953s | 0.001945s | 0.001977s | byte equality observed |
| append.test | 6 | 0.001454s | 0.001463s | 0.001436s | byte equality observed |
| append_select.test | 6 | 0.001440s | 0.001444s | 0.001420s | byte equality observed |
| as_tuple.test | 7 | 0.001547s | 0.001564s | 0.001532s | byte equality observed |
| as_tuple_select.test | 8 | 0.001446s | 0.001466s | 0.001442s | byte equality observed |
| bind_allocator.test | 1 | 0.001875s | 0.001883s | 0.001886s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001641s | 0.001561s | 0.001607s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001317s | 0.001287s | 0.001298s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001215s | 0.001194s | 0.001226s | byte equality observed |
| bind_executor.test | 1 | 0.001830s | 0.001753s | 0.001854s | byte equality observed |
| bind_executor_select.test | 1 | 0.002060s | 0.002051s | 0.001966s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001269s | 0.001276s | 0.001237s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001280s | 0.001315s | 0.001230s | byte equality observed |
| buffer.test | 10 | 0.001250s | 0.001250s | 0.001252s | byte equality observed |
| buffer_select.test | 10 | 0.001235s | 0.001252s | 0.001229s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001628s | 0.001681s | 0.001602s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001601s | 0.001654s | 0.001523s | byte equality observed |
| buffered_stream.test | 10 | 0.001606s | 0.001632s | 0.001638s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001590s | 0.001593s | 0.001644s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001624s | 0.001608s | 0.001640s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001628s | 0.001635s | 0.001608s | byte equality observed |
| buffers_iterator.test | 10 | 0.001205s | 0.001259s | 0.001207s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001159s | 0.001212s | 0.001180s | byte equality observed |
| cancel_after.test | 1 | 0.003625s | 0.003431s | 0.003479s | byte equality observed |
| cancel_after_select.test | 1 | 0.003037s | 0.002971s | 0.002971s | byte equality observed |
| cancel_at.test | 1 | 0.003576s | 0.003706s | 0.003715s | byte equality observed |
| cancel_at_select.test | 1 | 0.003541s | 0.003565s | 0.003432s | byte equality observed |
| co_composed.test | 10 | 0.001185s | 0.001245s | 0.001193s | byte equality observed |
| co_composed_select.test | 10 | 0.001182s | 0.001171s | 0.001191s | byte equality observed |
| compose.test | 1 | 0.001983s | 0.001864s | 0.002001s | byte equality observed |
| compose_select.test | 1 | 0.001639s | 0.001543s | 0.001589s | byte equality observed |
| composed.test | 1 | 0.002122s | 0.002179s | 0.002074s | byte equality observed |
| composed_select.test | 1 | 0.001760s | 0.001809s | 0.001756s | byte equality observed |
| config.test | 9 | 0.001264s | 0.001390s | 0.001242s | byte equality observed |
| config_select.test | 10 | 0.001300s | 0.001315s | 0.001318s | byte equality observed |
| connect_pipe.test | 10 | 0.001325s | 0.001397s | 0.001347s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001328s | 0.001361s | 0.001392s | byte equality observed |
| consign.test | 10 | 0.001394s | 0.001359s | 0.001328s | byte equality observed |
| consign_select.test | 10 | 0.001204s | 0.001278s | 0.001192s | byte equality observed |
| deadline_timer.test | 1 | 0.002716s | 0.002778s | 0.002697s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002429s | 0.002376s | 0.002347s | byte equality observed |
| deferred.test | 10 | 0.001159s | 0.001161s | 0.001172s | byte equality observed |
| deferred_select.test | 10 | 0.001105s | 0.001104s | 0.001112s | byte equality observed |
| disposition.test | 10 | 0.001160s | 0.001181s | 0.001175s | byte equality observed |
| disposition_select.test | 10 | 0.001162s | 0.001193s | 0.001164s | byte equality observed |
| error.test | 10 | 0.001143s | 0.001153s | 0.001138s | byte equality observed |
| error_select.test | 10 | 0.001150s | 0.001154s | 0.001142s | byte equality observed |
| inline_executor.test | 10 | 0.001161s | 0.001156s | 0.001154s | byte equality observed |
| inline_executor_select.test | 10 | 0.001159s | 0.001153s | 0.001141s | byte equality observed |
| inline_or_executor.test | 10 | 0.001164s | 0.001167s | 0.001154s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001159s | 0.001167s | 0.001149s | byte equality observed |
| io_context.test | 1 | 0.002075s | 0.002088s | 0.002094s | byte equality observed |
| io_context_select.test | 1 | 0.002405s | 0.002374s | 0.002431s | byte equality observed |
| io_context_strand.test | 1 | 0.002437s | 0.002404s | 0.002398s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002203s | 0.002149s | 0.002105s | byte equality observed |
| ip_host_name.test | 10 | 0.001169s | 0.001174s | 0.001144s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001118s | 0.001129s | 0.001112s | byte equality observed |
| ip_icmp.test | 10 | 0.001166s | 0.001165s | 0.001135s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001159s | 0.001163s | 0.001139s | byte equality observed |
| ip_multicast.test | 10 | 0.001252s | 0.001244s | 0.001226s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001227s | 0.001227s | 0.001221s | byte equality observed |
| ip_tcp.test | 10 | 0.001752s | 0.001755s | 0.001731s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001685s | 0.001686s | 0.001672s | byte equality observed |
| ip_udp.test | 10 | 0.001276s | 0.001357s | 0.001247s | byte equality observed |
| ip_udp_select.test | 10 | 0.001249s | 0.001384s | 0.001240s | byte equality observed |
| ip_unicast.test | 10 | 0.001223s | 0.001325s | 0.001207s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001213s | 0.001334s | 0.001187s | byte equality observed |
| ip_v6_only.test | 10 | 0.001302s | 0.001335s | 0.001205s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001305s | 0.001372s | 0.001189s | byte equality observed |
| is_read_buffered.test | 10 | 0.001299s | 0.001245s | 0.001113s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001259s | 0.001248s | 0.001205s | byte equality observed |
| is_write_buffered.test | 10 | 0.001290s | 0.001276s | 0.001222s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001241s | 0.001262s | 0.001254s | byte equality observed |
| prepend.test | 10 | 0.001307s | 0.001325s | 0.001313s | byte equality observed |
| prepend_select.test | 10 | 0.001323s | 0.001357s | 0.001249s | byte equality observed |
| read.test | 10 | 0.001790s | 0.001763s | 0.001676s | byte equality observed |
| read_at.test | 9 | 0.002210s | 0.002236s | 0.002172s | byte equality observed |
| read_at_select.test | 9 | 0.002159s | 0.002232s | 0.002107s | byte equality observed |
| read_select.test | 10 | 0.001758s | 0.001717s | 0.001693s | byte equality observed |
| read_until.test | 10 | 0.001463s | 0.001495s | 0.001451s | byte equality observed |
| read_until_select.test | 10 | 0.001503s | 0.001453s | 0.001451s | byte equality observed |
| recycling_allocator.test | 10 | 0.001221s | 0.001209s | 0.001195s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001254s | 0.001217s | 0.001239s | byte equality observed |
| signal_set.test | 10 | 0.001257s | 0.001262s | 0.001216s | byte equality observed |
| signal_set_select.test | 10 | 0.001269s | 0.001237s | 0.001201s | byte equality observed |
| socket_base.test | 10 | 0.001393s | 0.001372s | 0.001382s | byte equality observed |
| socket_base_select.test | 10 | 0.001407s | 0.001401s | 0.001370s | byte equality observed |
| spawn.test | 10 | 0.001485s | 0.001501s | 0.001474s | byte equality observed |
| spawn_select.test | 10 | 0.001478s | 0.001450s | 0.001484s | byte equality observed |
| static_thread_pool.test | 10 | 0.001275s | 0.001289s | 0.001182s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001236s | 0.001226s | 0.001148s | byte equality observed |
| strand.test | 1 | 0.002252s | 0.002135s | 0.002213s | byte equality observed |
| strand_select.test | 1 | 0.001923s | 0.001933s | 0.001845s | byte equality observed |
| streambuf.test | 10 | 0.001262s | 0.001278s | 0.001230s | byte equality observed |
| streambuf_select.test | 10 | 0.001261s | 0.001250s | 0.001228s | byte equality observed |
| thread_pool.test | 8 | 0.002922s | 0.002861s | 0.002834s | byte equality observed |
| thread_pool_select.test | 8 | 0.002844s | 0.002839s | 0.002806s | byte equality observed |
| write.test | 10 | 0.001807s | 0.001836s | 0.001782s | byte equality observed |
| write_at.test | 10 | 0.001992s | 0.001975s | 0.001846s | byte equality observed |
| write_at_select.test | 10 | 0.001946s | 0.001951s | 0.001926s | byte equality observed |
| write_select.test | 10 | 0.001819s | 0.001797s | 0.001750s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
