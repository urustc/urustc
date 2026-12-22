# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.630122 | 3.469665 | 3.000317 | 0.001834 | 0.001551 | 0.002054 |
| any_completion_executor_select.test | RUN | 0.641021 | 3.405086 | 3.131448 | 0.001563 | 0.001764 | 0.001732 |
| any_completion_handler.test | RUN | 0.611120 | 3.136229 | 2.837028 | 0.001478 | 0.001508 | 0.001438 |
| any_completion_handler_select.test | RUN | 0.628727 | 3.215381 | 2.895058 | 0.001505 | 0.001745 | 0.001290 |
| any_io_executor.test | RUN | 0.672925 | 3.656680 | 3.329739 | 0.001672 | 0.001509 | 0.001712 |
| any_io_executor_select.test | RUN | 0.687138 | 3.644745 | 3.450321 | 0.001330 | 0.001813 | 0.001865 |
| append.test | RUN | 0.534945 | 2.929664 | 2.468295 | 0.001027 | 0.001333 | 0.001491 |
| append_select.test | RUN | 0.537635 | 3.007306 | 2.463430 | 0.001375 | 0.001414 | 0.001318 |
| as_tuple.test | RUN | 0.688247 | 3.543156 | 3.496199 | 0.001390 | 0.001342 | 0.001304 |
| as_tuple_select.test | RUN | 0.691744 | 3.511985 | 3.423613 | 0.001490 | 0.001334 | 0.001252 |
| associated_allocator.test | LINK | 0.131461 | 0.288026 | 0.368891 | — | — | — |
| associated_allocator_select.test | LINK | 0.137829 | 0.285189 | 0.362289 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.146025 | 0.308315 | 0.399005 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.148861 | 0.310666 | 0.394511 | — | — | — |
| associated_executor.test | LINK | 0.215639 | 0.545922 | 0.692965 | — | — | — |
| associated_executor_select.test | LINK | 0.216658 | 0.547613 | 0.669057 | — | — | — |
| associated_immediate_executor.test | LINK | 0.196218 | 0.507476 | 0.598517 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.206533 | 0.512381 | 0.596456 | — | — | — |
| associator.test | LINK | 0.108657 | 0.240728 | 0.303234 | — | — | — |
| associator_select.test | LINK | 0.109826 | 0.239552 | 0.300883 | — | — | — |
| awaitable.test | LINK | 0.106609 | 0.243707 | 0.291053 | — | — | — |
| awaitable_select.test | LINK | 0.112845 | 0.242524 | 0.303751 | — | — | — |
| basic_datagram_socket.test | LINK | 0.339090 | 0.760158 | 1.147706 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.341217 | 0.780312 | 1.158445 | — | — | — |
| basic_deadline_timer.test | LINK | 0.398446 | 0.911305 | 1.313445 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.406345 | 0.921055 | 1.316978 | — | — | — |
| basic_file.test | LINK | 0.104797 | 0.238446 | 0.297988 | — | — | — |
| basic_file_select.test | LINK | 0.106198 | 0.241452 | 0.294690 | — | — | — |
| basic_random_access_file.test | LINK | 0.111030 | 0.241133 | 0.303829 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.107326 | 0.234753 | 0.298528 | — | — | — |
| basic_raw_socket.test | LINK | 0.340235 | 0.763333 | 1.122527 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.346734 | 0.780102 | 1.148150 | — | — | — |
| basic_readable_pipe.test | LINK | 0.326263 | 0.724849 | 0.982576 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.346314 | 0.767714 | 1.164972 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.340762 | 0.752718 | 1.097470 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.348080 | 0.778443 | 1.161102 | — | — | — |
| basic_signal_set.test | LINK | 0.314483 | 0.707877 | 0.905624 | — | — | — |
| basic_signal_set_select.test | LINK | 0.334691 | 0.744266 | 1.125686 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.349698 | 0.758988 | 1.146005 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.344920 | 0.786204 | 1.155590 | — | — | — |
| basic_stream_file.test | LINK | 0.107150 | 0.242376 | 0.303792 | — | — | — |
| basic_stream_file_select.test | LINK | 0.110007 | 0.243950 | 0.299269 | — | — | — |
| basic_stream_socket.test | LINK | 0.343442 | 0.755051 | 1.127679 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.348840 | 0.780616 | 1.172626 | — | — | — |
| basic_streambuf.test | LINK | 0.162822 | 0.345905 | 0.435142 | — | — | — |
| basic_streambuf_select.test | LINK | 0.166301 | 0.348958 | 0.437947 | — | — | — |
| basic_waitable_timer.test | LINK | 0.321783 | 0.726029 | 1.076849 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.331984 | 0.737990 | 1.079504 | — | — | — |
| basic_writable_pipe.test | LINK | 0.327770 | 0.736383 | 0.981493 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.346378 | 0.781856 | 1.204899 | — | — | — |
| bind_allocator.test | RUN | 0.575147 | 3.008224 | 2.663335 | 0.001769 | 0.001782 | 0.001353 |
| bind_allocator_select.test | RUN | 0.594439 | 2.958537 | 2.650169 | 0.001533 | 0.001525 | 0.001244 |
| bind_cancellation_slot.test | RUN | 0.585967 | 2.986629 | 2.784710 | 0.000977 | 0.000978 | 0.001035 |
| bind_cancellation_slot_select.test | RUN | 0.592087 | 3.005005 | 2.629062 | 0.001013 | 0.000996 | 0.001074 |
| bind_executor.test | RUN | 0.398256 | 2.066017 | 1.712222 | 0.001700 | 0.001706 | 0.001678 |
| bind_executor_select.test | RUN | 0.402329 | 2.092647 | 1.720526 | 0.001515 | 0.001553 | 0.001564 |
| bind_immediate_executor.test | RUN | 0.300701 | 1.715474 | 1.098217 | 0.000989 | 0.000964 | 0.000975 |
| bind_immediate_executor_select.test | RUN | 0.306874 | 1.677704 | 1.201694 | 0.000973 | 0.001005 | 0.000960 |
| buffer.test | RUN | 0.195308 | 0.706783 | 0.639674 | 0.000960 | 0.000921 | 0.000872 |
| buffer_select.test | RUN | 0.197620 | 0.708326 | 0.631722 | 0.000922 | 0.000914 | 0.000948 |
| buffer_registration.test | LINK | 0.139408 | 0.346676 | 0.369467 | — | — | — |
| buffer_registration_select.test | LINK | 0.139842 | 0.346924 | 0.369479 | — | — | — |
| buffered_read_stream.test | RUN | 0.694110 | 4.591894 | 3.884158 | 0.001299 | 0.001560 | 0.001718 |
| buffered_read_stream_select.test | RUN | 0.703204 | 4.761542 | 3.669432 | 0.001210 | 0.001658 | 0.001842 |
| buffered_stream.test | RUN | 0.999865 | 7.239127 | 6.853481 | 0.002056 | 0.001500 | 0.001892 |
| buffered_stream_select.test | RUN | 1.068268 | 7.227902 | 6.659164 | 0.001832 | 0.001794 | 0.001758 |
| buffered_write_stream.test | RUN | 1.202896 | 6.294461 | 5.977689 | 0.001934 | 0.001628 | 0.001613 |
| buffered_write_stream_select.test | RUN | 1.224023 | 6.345327 | 5.664546 | 0.001740 | 0.001628 | 0.001610 |
| buffers_iterator.test | RUN | 0.305250 | 0.556413 | 0.898061 | 0.001364 | 0.001231 | 0.001231 |
| buffers_iterator_select.test | RUN | 0.298778 | 0.556335 | 0.907104 | 0.001297 | 0.001223 | 0.001235 |
| cancel_after.test | RUN | 0.948737 | 4.853768 | 4.230035 | 0.003622 | 0.003381 | 0.003784 |
| cancel_after_select.test | RUN | 0.954040 | 4.783089 | 4.206216 | 0.003459 | 0.002865 | 0.003788 |
| cancel_at.test | RUN | 0.856812 | 4.327729 | 4.168425 | 0.003213 | 0.002963 | 0.003168 |
| cancel_at_select.test | RUN | 0.840115 | 4.215337 | 4.111259 | 0.003195 | 0.003102 | 0.003170 |
| cancellation_signal.test | LINK | 0.094533 | 0.207021 | 0.243939 | — | — | — |
| cancellation_signal_select.test | LINK | 0.104397 | 0.202238 | 0.330511 | — | — | — |
| cancellation_state.test | LINK | 0.120808 | 0.204241 | 0.380049 | — | — | — |
| cancellation_state_select.test | LINK | 0.121133 | 0.201126 | 0.384137 | — | — | — |
| cancellation_type.test | LINK | 0.110549 | 0.162280 | 0.300022 | — | — | — |
| cancellation_type_select.test | LINK | 0.107638 | 0.160530 | 0.293947 | — | — | — |
| co_composed.test | RUN | 0.113111 | 0.162976 | 0.302764 | 0.001139 | 0.000929 | 0.001137 |
| co_composed_select.test | RUN | 0.109368 | 0.161221 | 0.292074 | 0.001163 | 0.000936 | 0.001026 |
| co_spawn.test | LINK | 0.112650 | 0.161745 | 0.297389 | — | — | — |
| co_spawn_select.test | LINK | 0.109001 | 0.185312 | 0.294343 | — | — | — |
| completion_condition.test | LINK | 0.146443 | 0.357790 | 0.395753 | — | — | — |
| completion_condition_select.test | LINK | 0.141659 | 0.377072 | 0.399237 | — | — | — |
| compose.test | RUN | 0.727713 | 3.772061 | 3.423811 | 0.001861 | 0.001847 | 0.002176 |
| compose_select.test | RUN | 0.738865 | 3.747070 | 3.422983 | 0.001436 | 0.001294 | 0.001558 |
| composed.test | RUN | 0.729665 | 3.692934 | 3.320259 | 0.001452 | 0.001530 | 0.001710 |
| composed_select.test | RUN | 0.722179 | 3.653324 | 3.320546 | 0.001413 | 0.001588 | 0.001510 |
| config.test | RUN | 0.352648 | 2.397725 | 1.458854 | 0.001286 | 0.001337 | 0.001490 |
| config_select.test | RUN | 0.398815 | 2.484255 | 1.711781 | 0.001586 | 0.001319 | 0.001395 |
| connect.test | LINK | 1.302044 | 8.010686 | 7.131778 | — | — | — |
| connect_select.test | LINK | 1.332924 | 8.140365 | 7.216955 | — | — | — |
| connect_pipe.test | RUN | 0.616260 | 3.036516 | 2.620800 | 0.001498 | 0.001527 | 0.001563 |
| connect_pipe_select.test | RUN | 0.639186 | 3.134362 | 2.843446 | 0.001318 | 0.001315 | 0.001469 |
| consign.test | RUN | 0.525041 | 2.995204 | 2.422546 | 0.001334 | 0.001696 | 0.001420 |
| consign_select.test | RUN | 0.533314 | 2.996276 | 2.460269 | 0.001392 | 0.001316 | 0.001131 |
| coroutine.test | LINK | 0.115577 | 0.288155 | 0.333756 | — | — | — |
| coroutine_select.test | LINK | 0.119066 | 0.283127 | 0.336900 | — | — | — |
| deadline_timer.test | RUN | 0.772890 | 3.897327 | 3.506877 | 0.002678 | 0.003087 | 0.002282 |
| deadline_timer_select.test | RUN | 0.782345 | 3.804263 | 3.449707 | 0.002876 | 0.002824 | 0.003190 |
| deferred.test | RUN | 0.123061 | 0.270339 | 0.324635 | 0.001421 | 0.001224 | 0.001417 |
| deferred_select.test | RUN | 0.121594 | 0.263578 | 0.328552 | 0.001301 | 0.001198 | 0.001331 |
| detached.test | LINK | 0.137597 | 0.290615 | 0.359887 | — | — | — |
| detached_select.test | LINK | 0.137326 | 0.288968 | 0.355308 | — | — | — |
| disposition.test | RUN | 0.181293 | 0.716071 | 0.673315 | 0.000972 | 0.001320 | 0.001557 |
| disposition_select.test | RUN | 0.164010 | 0.699869 | 0.669233 | 0.000994 | 0.001261 | 0.001357 |
| error.test | RUN | 0.122854 | 0.664446 | 0.609557 | 0.000981 | 0.001211 | 0.001524 |
| error_select.test | RUN | 0.120987 | 0.682292 | 0.593818 | 0.000959 | 0.001166 | 0.001467 |
| file_base.test | LINK | 0.149024 | 0.547348 | 0.672636 | — | — | — |
| file_base_select.test | LINK | 0.148423 | 0.551737 | 0.576866 | — | — | — |
| fwd_first.test | LINK | 0.347050 | 0.950652 | 1.262820 | — | — | — |
| fwd_last.test | LINK | 0.341649 | 0.886201 | 1.211237 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.127479 | 0.313886 | 0.429118 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.129754 | 0.317012 | 0.417859 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.575560 | 3.031633 | 2.534181 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.569957 | 3.091822 | 2.500034 | — | — | — |
| generic_raw_protocol.test | LINK | 0.582688 | 3.009100 | 2.537254 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.571753 | 3.083255 | 2.493548 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.499114 | 2.545995 | 2.156611 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.498416 | 2.543752 | 2.136432 | — | — | — |
| generic_stream_protocol.test | LINK | 0.530523 | 2.724843 | 2.275777 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.529347 | 2.790798 | 2.285396 | — | — | — |
| high_resolution_timer.test | LINK | 0.218189 | 0.473361 | 0.664754 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.222472 | 0.490659 | 0.701473 | — | — | — |
| immediate.test | LINK | 0.150883 | 0.365187 | 0.407302 | — | — | — |
| immediate_select.test | LINK | 0.148062 | 0.369195 | 0.409819 | — | — | — |
| inline_executor.test | RUN | 0.184838 | 0.572503 | 0.627737 | 0.000919 | 0.000972 | 0.000929 |
| inline_executor_select.test | RUN | 0.183393 | 0.576056 | 0.622694 | 0.000915 | 0.000942 | 0.000930 |
| inline_or_executor.test | RUN | 0.318407 | 1.766446 | 1.234046 | 0.000967 | 0.000965 | 0.000949 |
| inline_or_executor_select.test | RUN | 0.327712 | 1.802995 | 1.337252 | 0.000915 | 0.000977 | 0.000979 |
| io_context.test | RUN | 0.475170 | 2.696102 | 2.241739 | 0.001938 | 0.001983 | 0.002041 |
| io_context_select.test | RUN | 0.479425 | 2.651412 | 2.181782 | 0.001719 | 0.001850 | 0.001952 |
| io_context_strand.test | RUN | 0.439022 | 2.262113 | 1.897286 | 0.001877 | 0.001680 | 0.001825 |
| io_context_strand_select.test | RUN | 0.437912 | 2.228860 | 1.900520 | 0.001754 | 0.001658 | 0.001667 |
| ip_address.test | LINK | 0.156380 | 0.516665 | 0.516216 | — | — | — |
| ip_address_select.test | LINK | 0.155103 | 0.511519 | 0.513561 | — | — | — |
| ip_address_v4.test | LINK | 0.162131 | 0.543665 | 0.570937 | — | — | — |
| ip_address_v4_select.test | LINK | 0.159352 | 0.537150 | 0.562721 | — | — | — |
| ip_address_v6.test | LINK | 0.205207 | 0.710018 | 1.097161 | — | — | — |
| ip_address_v6_select.test | LINK | 0.204765 | 0.705029 | 1.108628 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.135197 | 0.337531 | 0.705413 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.132171 | 0.332504 | 0.710256 | — | — | — |
| ip_basic_resolver.test | LINK | 0.219554 | 0.490343 | 1.077622 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.224154 | 0.554270 | 1.111197 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.074610 | 0.234475 | 0.307107 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.074548 | 0.237715 | 0.305665 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.134012 | 0.500793 | 0.699446 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.135101 | 0.492625 | 0.696005 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.128860 | 0.479976 | 0.668973 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.128541 | 0.473288 | 0.675235 | — | — | — |
| ip_host_name.test | RUN | 0.140306 | 0.645570 | 0.756945 | 0.000946 | 0.001350 | 0.001258 |
| ip_host_name_select.test | RUN | 0.137669 | 0.646066 | 0.771771 | 0.000895 | 0.001356 | 0.001307 |
| ip_icmp.test | RUN | 0.727314 | 6.236181 | 5.223063 | 0.001002 | 0.001219 | 0.001272 |
| ip_icmp_select.test | RUN | 0.716655 | 6.351410 | 5.031774 | 0.000989 | 0.001387 | 0.001271 |
| ip_multicast.test | RUN | 0.410960 | 3.118631 | 2.867812 | 0.001075 | 0.001314 | 0.001596 |
| ip_multicast_select.test | RUN | 0.419776 | 3.095649 | 2.824514 | 0.001035 | 0.001586 | 0.001464 |
| ip_resolver_query_base.test | LINK | 0.084533 | 0.259829 | 0.319213 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.085352 | 0.258591 | 0.312169 | — | — | — |
| ip_tcp.test | RUN | 1.083407 | 9.272869 | 8.266254 | 0.001300 | 0.001701 | 0.002126 |
| ip_tcp_select.test | RUN | 1.089148 | 9.669881 | 7.899231 | 0.001291 | 0.001742 | 0.001942 |
| ip_udp.test | RUN | 0.767926 | 6.574630 | 5.459649 | 0.001088 | 0.001312 | 0.001367 |
| ip_udp_select.test | RUN | 0.765196 | 6.796709 | 5.372702 | 0.001088 | 0.001431 | 0.001446 |
| ip_unicast.test | RUN | 0.373061 | 2.834870 | 2.545014 | 0.001031 | 0.001345 | 0.001399 |
| ip_unicast_select.test | RUN | 0.376068 | 2.855260 | 2.489811 | 0.001051 | 0.001323 | 0.001451 |
| ip_v6_only.test | RUN | 0.382200 | 2.964193 | 2.672500 | 0.001053 | 0.001460 | 0.001335 |
| ip_v6_only_select.test | RUN | 0.389834 | 3.009693 | 2.587808 | 0.001042 | 0.001415 | 0.001566 |
| is_read_buffered.test | RUN | 0.263543 | 0.849814 | 1.360925 | 0.000952 | 0.001364 | 0.001278 |
| is_read_buffered_select.test | RUN | 0.266404 | 0.867949 | 1.374770 | 0.000960 | 0.001188 | 0.001606 |
| is_write_buffered.test | RUN | 0.258840 | 0.861913 | 1.371068 | 0.000864 | 0.001299 | 0.001294 |
| is_write_buffered_select.test | RUN | 0.261375 | 0.868190 | 1.345896 | 0.000912 | 0.001232 | 0.001343 |
| local_basic_endpoint.test | LINK | 0.126097 | 0.485162 | 0.681608 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.131469 | 0.472126 | 0.698718 | — | — | — |
| local_connect_pair.test | LINK | 0.353142 | 2.846978 | 2.382437 | — | — | — |
| local_connect_pair_select.test | LINK | 0.353576 | 2.855353 | 2.379028 | — | — | — |
| local_datagram_protocol.test | LINK | 0.490733 | 3.777106 | 3.465607 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.498501 | 3.838704 | 3.358431 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.502598 | 3.695196 | 3.376374 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.502489 | 3.776121 | 3.393837 | — | — | — |
| local_stream_protocol.test | LINK | 0.463487 | 3.529444 | 3.246308 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.469753 | 3.578624 | 3.201745 | — | — | — |
| placeholders.test | LINK | 0.082973 | 0.256670 | 0.347198 | — | — | — |
| placeholders_select.test | LINK | 0.082226 | 0.258587 | 0.349165 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.226581 | 0.727908 | 1.013961 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.236310 | 0.753766 | 1.198758 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.225414 | 0.729265 | 0.983537 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.234285 | 0.770368 | 1.251604 | — | — | — |
| posix_descriptor_base.test | LINK | 0.088470 | 0.264115 | 0.331207 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.089611 | 0.271713 | 0.326726 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.594462 | 3.606669 | 3.144551 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.629492 | 3.670341 | 3.209693 | — | — | — |
| prepend.test | RUN | 0.526268 | 2.893362 | 2.478156 | 0.001292 | 0.001431 | 0.001380 |
| prepend_select.test | RUN | 0.532470 | 2.949578 | 2.483435 | 0.001440 | 0.001262 | 0.001327 |
| random_access_file.test | LINK | 0.303813 | 0.661838 | 0.804420 | — | — | — |
| random_access_file_select.test | LINK | 0.313720 | 0.702728 | 1.015685 | — | — | — |
| read.test | RUN | 2.873283 | 18.350017 | 14.886602 | 0.002034 | 0.001642 | 0.001997 |
| read_select.test | RUN | 2.890507 | 18.474354 | 14.801219 | 0.001980 | 0.001876 | 0.002025 |
| read_at.test | RUN | 2.761473 | 24.225265 | 19.707662 | 0.002388 | 0.002262 | 0.002170 |
| read_at_select.test | RUN | 2.770931 | 23.841406 | 19.981431 | 0.002154 | 0.002366 | 0.002170 |
| read_until.test | RUN | 1.228955 | 7.148760 | 5.341946 | 0.001523 | 0.001342 | 0.001542 |
| read_until_select.test | RUN | 1.244196 | 7.145303 | 5.479320 | 0.001498 | 0.001477 | 0.001660 |
| readable_pipe.test | LINK | 0.550478 | 2.926654 | 2.466471 | — | — | — |
| readable_pipe_select.test | LINK | 0.568994 | 3.075219 | 2.677510 | — | — | — |
| recycling_allocator.test | RUN | 0.163999 | 0.410118 | 0.485373 | 0.001264 | 0.001301 | 0.001369 |
| recycling_allocator_select.test | RUN | 0.164308 | 0.406837 | 0.483573 | 0.001272 | 0.001146 | 0.001317 |
| redirect_disposition.test | LINK | 0.736894 | 4.062881 | 3.817931 | — | — | — |
| redirect_disposition_select.test | LINK | 0.750075 | 4.131178 | 3.837069 | — | — | — |
| redirect_error.test | LINK | 0.662544 | 3.430048 | 3.301011 | — | — | — |
| redirect_error_select.test | LINK | 0.672690 | 3.357662 | 3.319919 | — | — | — |
| registered_buffer.test | LINK | 0.158387 | 0.337178 | 0.435011 | — | — | — |
| registered_buffer_select.test | LINK | 0.157304 | 0.328675 | 0.438803 | — | — | — |
| signal_set.test | RUN | 0.531475 | 2.848923 | 2.314904 | 0.001456 | 0.001332 | 0.001374 |
| signal_set_select.test | RUN | 0.555330 | 2.940133 | 2.551390 | 0.001396 | 0.001254 | 0.001343 |
| signal_set_base.test | LINK | 0.128645 | 0.257805 | 0.320710 | — | — | — |
| signal_set_base_select.test | LINK | 0.126264 | 0.262348 | 0.316634 | — | — | — |
| socket_base.test | RUN | 0.706422 | 4.143543 | 3.520580 | 0.001459 | 0.001387 | 0.001428 |
| socket_base_select.test | RUN | 0.713981 | 4.025454 | 3.538151 | 0.001535 | 0.001484 | 0.001306 |
| spawn.test | RUN | 1.179798 | 6.998695 | 6.081996 | 0.001722 | 0.001583 | 0.001688 |
| spawn_select.test | RUN | 1.179974 | 6.919533 | 6.130632 | 0.001227 | 0.001750 | 0.001612 |
| static_thread_pool.test | RUN | 0.292243 | 0.635047 | 0.774079 | 0.001307 | 0.001389 | 0.001267 |
| static_thread_pool_select.test | RUN | 0.304928 | 0.682522 | 0.980895 | 0.001222 | 0.001255 | 0.001415 |
| steady_timer.test | LINK | 0.323536 | 0.704952 | 1.113820 | — | — | — |
| steady_timer_select.test | LINK | 0.340119 | 0.720109 | 1.149868 | — | — | — |
| strand.test | RUN | 0.738425 | 3.970157 | 3.598703 | 0.002142 | 0.002091 | 0.002080 |
| strand_select.test | RUN | 0.751667 | 3.899184 | 3.663189 | 0.001716 | 0.001866 | 0.002199 |
| stream_file.test | LINK | 0.301884 | 0.601479 | 0.841688 | — | — | — |
| stream_file_select.test | LINK | 0.318427 | 0.565504 | 1.047021 | — | — | — |
| streambuf.test | RUN | 0.192246 | 0.372206 | 0.561026 | 0.000924 | 0.000926 | 0.001520 |
| streambuf_select.test | RUN | 0.178524 | 0.365295 | 0.537053 | 0.000917 | 0.000913 | 0.000879 |
| system_timer.test | LINK | 0.470004 | 2.523902 | 2.162498 | — | — | — |
| system_timer_select.test | LINK | 0.471677 | 2.458299 | 2.071387 | — | — | — |
| system_context.test | LINK | 0.197568 | 0.420439 | 0.490863 | — | — | — |
| system_context_select.test | LINK | 0.205572 | 0.446686 | 0.604942 | — | — | — |
| system_executor.test | LINK | 0.269018 | 1.423896 | 0.993728 | — | — | — |
| system_executor_select.test | LINK | 0.275322 | 1.377705 | 1.097195 | — | — | — |
| this_coro.test | LINK | 0.073310 | 0.159487 | 0.191228 | — | — | — |
| this_coro_select.test | LINK | 0.075115 | 0.157004 | 0.189165 | — | — | — |
| thread_pool.test | RUN | 0.324737 | 1.816891 | 1.305368 | 0.001769 | 0.001563 | 0.001751 |
| thread_pool_select.test | RUN | 0.334117 | 1.836500 | 1.396839 | 0.001706 | 0.001488 | 0.001777 |
| time_traits.test | LINK | 0.167091 | 0.332352 | 0.396176 | — | — | — |
| time_traits_select.test | LINK | 0.168084 | 0.365124 | 0.388091 | — | — | — |
| ts_buffer.test | LINK | 0.161869 | 0.556455 | 0.420407 | — | — | — |
| ts_buffer_select.test | LINK | 0.163037 | 0.549357 | 0.416547 | — | — | — |
| ts_executor.test | LINK | 0.230688 | 0.784884 | 0.668658 | — | — | — |
| ts_executor_select.test | LINK | 0.242174 | 0.826043 | 0.874815 | — | — | — |
| ts_internet.test | LINK | 0.251197 | 0.852328 | 1.150611 | — | — | — |
| ts_internet_select.test | LINK | 0.259489 | 0.862616 | 1.181753 | — | — | — |
| ts_io_context.test | LINK | 0.204560 | 0.650288 | 0.796660 | — | — | — |
| ts_io_context_select.test | LINK | 0.211648 | 0.688139 | 0.999319 | — | — | — |
| ts_net.test | LINK | 0.303677 | 1.020668 | 1.631221 | — | — | — |
| ts_net_select.test | LINK | 0.309322 | 1.051970 | 1.671088 | — | — | — |
| ts_netfwd.test | LINK | 0.301130 | 1.026273 | 1.594385 | — | — | — |
| ts_netfwd_select.test | LINK | 0.310399 | 1.044620 | 1.647264 | — | — | — |
| ts_socket.test | LINK | 0.249535 | 0.791643 | 1.207532 | — | — | — |
| ts_socket_select.test | LINK | 0.254245 | 0.818966 | 1.261683 | — | — | — |
| ts_timer.test | LINK | 0.220545 | 0.714817 | 1.074059 | — | — | — |
| ts_timer_select.test | LINK | 0.224432 | 0.736840 | 1.087912 | — | — | — |
| use_awaitable.test | LINK | 0.073740 | 0.238276 | 0.302873 | — | — | — |
| use_awaitable_select.test | LINK | 0.075237 | 0.238900 | 0.295919 | — | — | — |
| wait_traits.test | LINK | 0.073748 | 0.239412 | 0.302094 | — | — | — |
| wait_traits_select.test | LINK | 0.074940 | 0.237937 | 0.303257 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.074930 | 0.234592 | 0.299038 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.074627 | 0.237196 | 0.298377 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.074296 | 0.239767 | 0.301143 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.075009 | 0.235531 | 0.296530 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.075801 | 0.236304 | 0.299903 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.075212 | 0.238296 | 0.298269 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.073882 | 0.239056 | 0.295434 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.074350 | 0.235881 | 0.289484 | — | — | — |
| windows_object_handle.test | LINK | 0.207717 | 0.649355 | 0.798731 | — | — | — |
| windows_object_handle_select.test | LINK | 0.217333 | 0.696594 | 1.006760 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.216976 | 0.688742 | 0.884411 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.223501 | 0.729129 | 1.082892 | — | — | — |
| windows_random_access_handle.test | LINK | 0.208545 | 0.659008 | 0.799328 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.215743 | 0.685596 | 1.003337 | — | — | — |
| windows_stream_handle.test | LINK | 0.207088 | 0.652051 | 0.798568 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.214431 | 0.694499 | 1.010945 | — | — | — |
| writable_pipe.test | LINK | 0.417430 | 2.950710 | 2.600508 | — | — | — |
| writable_pipe_select.test | LINK | 0.546303 | 3.047225 | 2.686143 | — | — | — |
| write.test | RUN | 2.756595 | 15.151811 | 14.346590 | 0.002070 | 0.001760 | 0.001882 |
| write_select.test | RUN | 2.785474 | 15.416488 | 14.600379 | 0.002048 | 0.001798 | 0.001875 |
| write_at.test | RUN | 2.716455 | 20.549484 | 18.138060 | 0.002201 | 0.001916 | 0.002000 |
| write_at_select.test | RUN | 2.693554 | 20.389632 | 18.294976 | 0.002318 | 0.002022 | 0.002005 |
| any_executor.test | RUN | 0.937675 | 6.717169 | 6.043356 | 0.002111 | 0.002156 | 0.001696 |
| blocking.test | RUN | 1.572076 | 9.020701 | 11.807421 | 0.003434 | 0.003355 | 0.003400 |
| blocking_adaptation.test | RUN | 0.810374 | 3.722032 | 5.334445 | 0.002102 | 0.002210 | 0.002120 |
| context_as.test | RUN | 0.458944 | 2.616095 | 1.783759 | 0.001125 | 0.001513 | 0.001309 |
| executor.test | RUN | 0.108522 | 0.242630 | 0.311627 | 0.001374 | 0.001240 | 0.001334 |
| inline_exception_handling.test | RUN | 1.578370 | 7.996480 | 11.121053 | 0.002280 | 0.002272 | 0.002465 |
| invocable_archetype.test | RUN | 0.112829 | 0.245108 | 0.299101 | 0.001337 | 0.001223 | 0.001279 |
| mapping.test | RUN | 1.435846 | 8.362176 | 11.569077 | 0.002434 | 0.002374 | 0.002490 |
| outstanding_work.test | RUN | 0.735019 | 3.656473 | 4.948030 | 0.002170 | 0.002266 | 0.002340 |
| prefer_only.test | RUN | 0.259716 | 1.423071 | 1.108424 | 0.001425 | 0.001409 | 0.001348 |
| relationship.test | RUN | 0.637010 | 3.557832 | 4.964305 | 0.001557 | 0.002058 | 0.001577 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.013×, 1.004× | 0.991× |
| clang | 0.999× | 1.001×, 0.996× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001219s | 0.001234s | 0.001245s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001208s | 0.001200s | 0.001270s | byte equality observed |
| any_completion_handler.test | 10 | 0.001012s | 0.001021s | 0.001026s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001010s | 0.001010s | 0.001022s | byte equality observed |
| any_io_executor.test | 7 | 0.001203s | 0.001205s | 0.001233s | byte equality observed |
| any_io_executor_select.test | 6 | 0.001222s | 0.001219s | 0.001251s | byte equality observed |
| append.test | 10 | 0.000969s | 0.000971s | 0.000981s | byte equality observed |
| append_select.test | 10 | 0.000957s | 0.000947s | 0.000939s | byte equality observed |
| as_tuple.test | 10 | 0.001019s | 0.001019s | 0.001039s | byte equality observed |
| as_tuple_select.test | 10 | 0.000960s | 0.000977s | 0.000970s | byte equality observed |
| bind_allocator.test | 1 | 0.001481s | 0.001420s | 0.001505s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001097s | 0.001186s | 0.001224s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000909s | 0.000884s | 0.000899s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000798s | 0.000800s | 0.000808s | byte equality observed |
| bind_executor.test | 1 | 0.001520s | 0.001460s | 0.001547s | byte equality observed |
| bind_executor_select.test | 1 | 0.001755s | 0.001769s | 0.001823s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000904s | 0.000911s | 0.000861s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000835s | 0.000867s | 0.000862s | byte equality observed |
| buffer.test | 10 | 0.000824s | 0.000822s | 0.000863s | byte equality observed |
| buffer_select.test | 10 | 0.000828s | 0.000814s | 0.000830s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001035s | 0.001040s | 0.001048s | byte equality observed |
| buffered_read_stream_select.test | 9 | 0.001016s | 0.001009s | 0.001021s | byte equality observed |
| buffered_stream.test | 10 | 0.001019s | 0.001014s | 0.001003s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000997s | 0.000980s | 0.001010s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001008s | 0.000978s | 0.000999s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000996s | 0.000951s | 0.000974s | byte equality observed |
| buffers_iterator.test | 10 | 0.000820s | 0.000805s | 0.000809s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000773s | 0.000760s | 0.000800s | byte equality observed |
| cancel_after.test | 1 | 0.003272s | 0.003125s | 0.003829s | byte equality observed |
| cancel_after_select.test | 1 | 0.002752s | 0.002582s | 0.003059s | byte equality observed |
| cancel_at.test | 1 | 0.003502s | 0.003296s | 0.003725s | byte equality observed |
| cancel_at_select.test | 1 | 0.003462s | 0.003236s | 0.003594s | byte equality observed |
| co_composed.test | 10 | 0.000862s | 0.000864s | 0.000867s | byte equality observed |
| co_composed_select.test | 10 | 0.000782s | 0.000812s | 0.000797s | byte equality observed |
| compose.test | 1 | 0.001520s | 0.001536s | 0.001610s | byte equality observed |
| compose_select.test | 1 | 0.001243s | 0.001230s | 0.001289s | byte equality observed |
| composed.test | 1 | 0.001760s | 0.001785s | 0.001860s | byte equality observed |
| composed_select.test | 1 | 0.001414s | 0.001363s | 0.001368s | byte equality observed |
| config.test | 10 | 0.000932s | 0.000927s | 0.000897s | byte equality observed |
| config_select.test | 10 | 0.000872s | 0.000907s | 0.000850s | byte equality observed |
| connect_pipe.test | 10 | 0.000908s | 0.000886s | 0.000873s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000871s | 0.000887s | 0.000860s | byte equality observed |
| consign.test | 10 | 0.000883s | 0.000867s | 0.000878s | byte equality observed |
| consign_select.test | 10 | 0.000844s | 0.000837s | 0.000843s | byte equality observed |
| deadline_timer.test | 1 | 0.002316s | 0.002197s | 0.002483s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001940s | 0.001924s | 0.002077s | byte equality observed |
| deferred.test | 10 | 0.000812s | 0.000801s | 0.000830s | byte equality observed |
| deferred_select.test | 10 | 0.000732s | 0.000755s | 0.000747s | byte equality observed |
| disposition.test | 10 | 0.000772s | 0.000779s | 0.000792s | byte equality observed |
| disposition_select.test | 10 | 0.000778s | 0.000762s | 0.000784s | byte equality observed |
| error.test | 10 | 0.000753s | 0.000767s | 0.000773s | byte equality observed |
| error_select.test | 10 | 0.000747s | 0.000760s | 0.000764s | byte equality observed |
| inline_executor.test | 10 | 0.000761s | 0.000751s | 0.000760s | byte equality observed |
| inline_executor_select.test | 10 | 0.000766s | 0.000751s | 0.000763s | byte equality observed |
| inline_or_executor.test | 10 | 0.000777s | 0.000788s | 0.000773s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000783s | 0.000778s | 0.000779s | byte equality observed |
| io_context.test | 1 | 0.001815s | 0.001817s | 0.001858s | byte equality observed |
| io_context_select.test | 1 | 0.002173s | 0.002083s | 0.002249s | byte equality observed |
| io_context_strand.test | 1 | 0.002061s | 0.002109s | 0.002208s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001779s | 0.001825s | 0.001842s | byte equality observed |
| ip_host_name.test | 10 | 0.000843s | 0.000848s | 0.000839s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000765s | 0.000755s | 0.000757s | byte equality observed |
| ip_icmp.test | 10 | 0.000774s | 0.000792s | 0.000749s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000774s | 0.000780s | 0.000740s | byte equality observed |
| ip_multicast.test | 10 | 0.000855s | 0.000847s | 0.000842s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000830s | 0.000826s | 0.000822s | byte equality observed |
| ip_tcp.test | 10 | 0.001047s | 0.001045s | 0.001052s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001004s | 0.001005s | 0.001019s | byte equality observed |
| ip_udp.test | 10 | 0.000860s | 0.000859s | 0.000852s | byte equality observed |
| ip_udp_select.test | 10 | 0.000848s | 0.000844s | 0.000856s | byte equality observed |
| ip_unicast.test | 10 | 0.000804s | 0.000813s | 0.000817s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000801s | 0.000802s | 0.000801s | byte equality observed |
| ip_v6_only.test | 10 | 0.000814s | 0.000813s | 0.000807s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000801s | 0.000807s | 0.000785s | byte equality observed |
| is_read_buffered.test | 10 | 0.000745s | 0.000744s | 0.000736s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000745s | 0.000739s | 0.000737s | byte equality observed |
| is_write_buffered.test | 10 | 0.000750s | 0.000735s | 0.000744s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000747s | 0.000742s | 0.000738s | byte equality observed |
| prepend.test | 10 | 0.000799s | 0.000813s | 0.000797s | byte equality observed |
| prepend_select.test | 10 | 0.000782s | 0.000791s | 0.000770s | byte equality observed |
| read.test | 10 | 0.001125s | 0.001120s | 0.001080s | byte equality observed |
| read_at.test | 10 | 0.001336s | 0.001441s | 0.001324s | byte equality observed |
| read_at_select.test | 10 | 0.001342s | 0.001436s | 0.001315s | byte equality observed |
| read_select.test | 10 | 0.001171s | 0.001163s | 0.001084s | byte equality observed |
| read_until.test | 10 | 0.000964s | 0.000965s | 0.000885s | byte equality observed |
| read_until_select.test | 10 | 0.000967s | 0.000936s | 0.000888s | byte equality observed |
| recycling_allocator.test | 10 | 0.000804s | 0.000815s | 0.000752s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000813s | 0.000831s | 0.000754s | byte equality observed |
| signal_set.test | 10 | 0.000813s | 0.000863s | 0.000809s | byte equality observed |
| signal_set_select.test | 10 | 0.000826s | 0.000861s | 0.000816s | byte equality observed |
| socket_base.test | 10 | 0.000903s | 0.000894s | 0.000888s | byte equality observed |
| socket_base_select.test | 10 | 0.000890s | 0.000901s | 0.000912s | byte equality observed |
| spawn.test | 10 | 0.000974s | 0.000985s | 0.000991s | byte equality observed |
| spawn_select.test | 10 | 0.000954s | 0.000981s | 0.000984s | byte equality observed |
| static_thread_pool.test | 10 | 0.000810s | 0.000783s | 0.000810s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000773s | 0.000773s | 0.000790s | byte equality observed |
| strand.test | 1 | 0.001685s | 0.001667s | 0.001894s | byte equality observed |
| strand_select.test | 1 | 0.001442s | 0.001423s | 0.001444s | byte equality observed |
| streambuf.test | 10 | 0.000873s | 0.000878s | 0.000863s | byte equality observed |
| streambuf_select.test | 10 | 0.000844s | 0.000838s | 0.000846s | byte equality observed |
| thread_pool.test | 10 | 0.001535s | 0.001525s | 0.001560s | byte equality observed |
| thread_pool_select.test | 10 | 0.001513s | 0.001547s | 0.001527s | byte equality observed |
| write.test | 10 | 0.001234s | 0.001172s | 0.001194s | byte equality observed |
| write_at.test | 10 | 0.001341s | 0.001288s | 0.001278s | byte equality observed |
| write_at_select.test | 10 | 0.001321s | 0.001302s | 0.001255s | byte equality observed |
| write_select.test | 10 | 0.001237s | 0.001138s | 0.001141s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
