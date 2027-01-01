# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.549446 | 3.319496 | 2.430364 | 0.002338 | 0.002498 | 0.001986 |
| any_completion_executor_select.test | RUN | 0.567274 | 3.372513 | 2.661803 | 0.002431 | 0.002623 | 0.002170 |
| any_completion_handler.test | RUN | 0.625074 | 3.082848 | 2.301930 | 0.001574 | 0.002126 | 0.001509 |
| any_completion_handler_select.test | RUN | 0.611598 | 3.190015 | 2.451927 | 0.001708 | 0.002165 | 0.001745 |
| any_io_executor.test | RUN | 0.597943 | 3.630930 | 2.795531 | 0.001717 | 0.002700 | 0.002098 |
| any_io_executor_select.test | RUN | 0.606063 | 3.631659 | 2.799846 | 0.002046 | 0.002836 | 0.002303 |
| append.test | RUN | 0.538925 | 2.921066 | 2.047042 | 0.001730 | 0.002035 | 0.001682 |
| append_select.test | RUN | 0.527588 | 3.007681 | 2.061878 | 0.001815 | 0.002080 | 0.001624 |
| as_tuple.test | RUN | 0.667020 | 3.532651 | 2.867656 | 0.001812 | 0.001910 | 0.001493 |
| as_tuple_select.test | RUN | 0.655725 | 3.507824 | 2.808490 | 0.001448 | 0.001875 | 0.001461 |
| associated_allocator.test | LINK | 0.141304 | 0.301165 | 0.315445 | — | — | — |
| associated_allocator_select.test | LINK | 0.146017 | 0.298898 | 0.310150 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.152841 | 0.339165 | 0.326358 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.156271 | 0.338202 | 0.361734 | — | — | — |
| associated_executor.test | LINK | 0.221485 | 0.551307 | 0.575151 | — | — | — |
| associated_executor_select.test | LINK | 0.217740 | 0.576219 | 0.558478 | — | — | — |
| associated_immediate_executor.test | LINK | 0.206178 | 0.539827 | 0.507937 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.206708 | 0.509803 | 0.477984 | — | — | — |
| associator.test | LINK | 0.118067 | 0.250850 | 0.259704 | — | — | — |
| associator_select.test | LINK | 0.114902 | 0.255953 | 0.245232 | — | — | — |
| awaitable.test | LINK | 0.117689 | 0.297263 | 0.249064 | — | — | — |
| awaitable_select.test | LINK | 0.116324 | 0.250448 | 0.251356 | — | — | — |
| basic_datagram_socket.test | LINK | 0.335300 | 0.784290 | 0.930425 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.352341 | 0.795820 | 0.947861 | — | — | — |
| basic_deadline_timer.test | LINK | 0.400816 | 0.940021 | 1.063410 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.418124 | 0.952907 | 1.090786 | — | — | — |
| basic_file.test | LINK | 0.118264 | 0.252876 | 0.263780 | — | — | — |
| basic_file_select.test | LINK | 0.116255 | 0.249309 | 0.260018 | — | — | — |
| basic_random_access_file.test | LINK | 0.120443 | 0.242188 | 0.252559 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.121040 | 0.242653 | 0.258540 | — | — | — |
| basic_raw_socket.test | LINK | 0.355527 | 0.767343 | 0.969645 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.353704 | 0.796704 | 1.017942 | — | — | — |
| basic_readable_pipe.test | LINK | 0.348890 | 0.722380 | 0.846916 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.364495 | 0.778302 | 1.006761 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.347726 | 0.759345 | 0.924308 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.344747 | 0.785151 | 0.951957 | — | — | — |
| basic_signal_set.test | LINK | 0.324234 | 0.696707 | 0.751095 | — | — | — |
| basic_signal_set_select.test | LINK | 0.339079 | 0.752187 | 0.895602 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.343724 | 0.779019 | 0.917903 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.348876 | 0.811365 | 0.961739 | — | — | — |
| basic_stream_file.test | LINK | 0.111794 | 0.238375 | 0.256823 | — | — | — |
| basic_stream_file_select.test | LINK | 0.113889 | 0.236898 | 0.251196 | — | — | — |
| basic_stream_socket.test | LINK | 0.339966 | 0.773625 | 0.930431 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.360624 | 0.821030 | 0.937316 | — | — | — |
| basic_streambuf.test | LINK | 0.167457 | 0.345938 | 0.364261 | — | — | — |
| basic_streambuf_select.test | LINK | 0.165538 | 0.349729 | 0.363269 | — | — | — |
| basic_waitable_timer.test | LINK | 0.325790 | 0.724777 | 0.900710 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.324820 | 0.741669 | 0.913416 | — | — | — |
| basic_writable_pipe.test | LINK | 0.320308 | 0.735644 | 0.827465 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.358694 | 0.793453 | 0.999545 | — | — | — |
| bind_allocator.test | RUN | 0.600114 | 2.930322 | 2.274627 | 0.001598 | 0.002280 | 0.002008 |
| bind_allocator_select.test | RUN | 0.616360 | 2.958978 | 2.261193 | 0.001570 | 0.002058 | 0.001785 |
| bind_cancellation_slot.test | RUN | 0.599309 | 3.007215 | 2.310270 | 0.001779 | 0.001476 | 0.001273 |
| bind_cancellation_slot_select.test | RUN | 0.584890 | 3.004172 | 2.223020 | 0.001381 | 0.001581 | 0.001187 |
| bind_executor.test | RUN | 0.385682 | 2.083962 | 1.454965 | 0.002085 | 0.002604 | 0.001820 |
| bind_executor_select.test | RUN | 0.392860 | 2.140137 | 1.406059 | 0.001776 | 0.002241 | 0.001650 |
| bind_immediate_executor.test | RUN | 0.288548 | 1.661798 | 0.863899 | 0.001328 | 0.001546 | 0.001128 |
| bind_immediate_executor_select.test | RUN | 0.293276 | 1.648520 | 0.967707 | 0.001042 | 0.001355 | 0.001179 |
| buffer.test | RUN | 0.179786 | 0.679778 | 0.578583 | 0.001197 | 0.001478 | 0.001172 |
| buffer_select.test | RUN | 0.179677 | 0.690571 | 0.580075 | 0.001216 | 0.001324 | 0.001083 |
| buffer_registration.test | LINK | 0.139544 | 0.338360 | 0.315285 | — | — | — |
| buffer_registration_select.test | LINK | 0.140112 | 0.332448 | 0.317334 | — | — | — |
| buffered_read_stream.test | RUN | 0.634375 | 4.341526 | 3.027669 | 0.001393 | 0.002316 | 0.002068 |
| buffered_read_stream_select.test | RUN | 0.634110 | 4.326181 | 2.999777 | 0.001582 | 0.002083 | 0.001755 |
| buffered_stream.test | RUN | 0.858319 | 7.059233 | 5.652043 | 0.002116 | 0.002380 | 0.001961 |
| buffered_stream_select.test | RUN | 0.871051 | 7.101181 | 5.598639 | 0.001836 | 0.002538 | 0.002218 |
| buffered_write_stream.test | RUN | 1.039174 | 5.983264 | 4.934674 | 0.002254 | 0.002410 | 0.002078 |
| buffered_write_stream_select.test | RUN | 1.068591 | 6.106836 | 4.684774 | 0.002161 | 0.002410 | 0.002081 |
| buffers_iterator.test | RUN | 0.251449 | 0.542265 | 0.790013 | 0.001520 | 0.001796 | 0.001412 |
| buffers_iterator_select.test | RUN | 0.252856 | 0.489996 | 0.773986 | 0.001525 | 0.001332 | 0.001490 |
| cancel_after.test | RUN | 0.838255 | 4.547085 | 3.496207 | 0.003068 | 0.004166 | 0.002307 |
| cancel_after_select.test | RUN | 0.838637 | 4.562654 | 3.469106 | 0.002958 | 0.003606 | 0.002306 |
| cancel_at.test | RUN | 0.742689 | 4.328124 | 3.466005 | 0.002889 | 0.003843 | 0.002033 |
| cancel_at_select.test | RUN | 0.702659 | 4.232506 | 3.455946 | 0.002633 | 0.003570 | 0.002062 |
| cancellation_signal.test | LINK | 0.107102 | 0.199139 | 0.306095 | — | — | — |
| cancellation_signal_select.test | LINK | 0.105845 | 0.206910 | 0.315886 | — | — | — |
| cancellation_state.test | LINK | 0.126381 | 0.209853 | 0.309463 | — | — | — |
| cancellation_state_select.test | LINK | 0.127173 | 0.212947 | 0.321647 | — | — | — |
| cancellation_type.test | LINK | 0.128218 | 0.163844 | 0.278912 | — | — | — |
| cancellation_type_select.test | LINK | 0.118469 | 0.163567 | 0.283309 | — | — | — |
| co_composed.test | RUN | 0.115702 | 0.173440 | 0.282048 | 0.001244 | 0.001471 | 0.001347 |
| co_composed_select.test | RUN | 0.113633 | 0.221678 | 0.284048 | 0.001552 | 0.001702 | 0.001517 |
| co_spawn.test | LINK | 0.116735 | 0.232494 | 0.261984 | — | — | — |
| co_spawn_select.test | LINK | 0.116064 | 0.229478 | 0.255086 | — | — | — |
| completion_condition.test | LINK | 0.143184 | 0.358021 | 0.338095 | — | — | — |
| completion_condition_select.test | LINK | 0.146882 | 0.354066 | 0.343804 | — | — | — |
| compose.test | RUN | 0.674898 | 3.583231 | 2.856476 | 0.001899 | 0.002448 | 0.001736 |
| compose_select.test | RUN | 0.693237 | 3.482069 | 2.859697 | 0.001830 | 0.002356 | 0.001386 |
| composed.test | RUN | 0.662612 | 3.519783 | 2.829074 | 0.001803 | 0.002162 | 0.001540 |
| composed_select.test | RUN | 0.670585 | 3.456644 | 2.817412 | 0.001578 | 0.002034 | 0.001530 |
| config.test | RUN | 0.329347 | 2.201893 | 1.274831 | 0.001783 | 0.001700 | 0.001611 |
| config_select.test | RUN | 0.393947 | 2.336899 | 1.442655 | 0.001762 | 0.001836 | 0.001544 |
| connect.test | LINK | 1.171648 | 7.465204 | 5.874001 | — | — | — |
| connect_select.test | LINK | 1.156093 | 7.413730 | 5.873311 | — | — | — |
| connect_pipe.test | RUN | 0.580147 | 2.858215 | 2.151720 | 0.001890 | 0.001998 | 0.001715 |
| connect_pipe_select.test | RUN | 0.604367 | 2.973094 | 2.338509 | 0.001810 | 0.002076 | 0.001770 |
| consign.test | RUN | 0.508011 | 2.803574 | 1.984286 | 0.001857 | 0.001887 | 0.001720 |
| consign_select.test | RUN | 0.516065 | 2.881225 | 1.986742 | 0.001784 | 0.001943 | 0.001674 |
| coroutine.test | LINK | 0.126946 | 0.267381 | 0.268083 | — | — | — |
| coroutine_select.test | LINK | 0.122232 | 0.277114 | 0.267198 | — | — | — |
| deadline_timer.test | RUN | 0.743258 | 3.679758 | 2.862609 | 0.003138 | 0.003427 | 0.003594 |
| deadline_timer_select.test | RUN | 0.758042 | 3.677355 | 2.883110 | 0.002822 | 0.002892 | 0.002579 |
| deferred.test | RUN | 0.125780 | 0.246361 | 0.277694 | 0.001688 | 0.001748 | 0.001510 |
| deferred_select.test | RUN | 0.127704 | 0.250425 | 0.288169 | 0.001727 | 0.001763 | 0.001472 |
| detached.test | LINK | 0.143993 | 0.278715 | 0.313319 | — | — | — |
| detached_select.test | LINK | 0.146560 | 0.276092 | 0.317835 | — | — | — |
| disposition.test | RUN | 0.175459 | 0.675090 | 0.585430 | 0.001464 | 0.001728 | 0.001661 |
| disposition_select.test | RUN | 0.149002 | 0.669227 | 0.574126 | 0.001460 | 0.001921 | 0.001426 |
| error.test | RUN | 0.134145 | 0.627059 | 0.523965 | 0.001446 | 0.001863 | 0.001509 |
| error_select.test | RUN | 0.132611 | 0.653243 | 0.499800 | 0.001420 | 0.001918 | 0.001564 |
| file_base.test | LINK | 0.166736 | 0.610461 | 0.521018 | — | — | — |
| file_base_select.test | LINK | 0.162494 | 0.535101 | 0.431483 | — | — | — |
| fwd_first.test | LINK | 0.349188 | 0.863072 | 0.952864 | — | — | — |
| fwd_last.test | LINK | 0.352418 | 0.791734 | 0.981525 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.142432 | 0.377505 | 0.344858 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.140678 | 0.333441 | 0.347022 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.555110 | 2.953858 | 2.012210 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.579539 | 3.058692 | 1.948045 | — | — | — |
| generic_raw_protocol.test | LINK | 0.565740 | 2.903086 | 1.972298 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.545259 | 2.999484 | 1.918610 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.482817 | 2.453902 | 1.654786 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.476115 | 2.500679 | 1.697743 | — | — | — |
| generic_stream_protocol.test | LINK | 0.520490 | 2.722959 | 1.806468 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.523009 | 2.694950 | 1.797930 | — | — | — |
| high_resolution_timer.test | LINK | 0.225941 | 0.488073 | 0.540755 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.234161 | 0.492189 | 0.567704 | — | — | — |
| immediate.test | LINK | 0.154769 | 0.371934 | 0.340283 | — | — | — |
| immediate_select.test | LINK | 0.155480 | 0.381175 | 0.337129 | — | — | — |
| inline_executor.test | RUN | 0.189869 | 0.590902 | 0.501936 | 0.001313 | 0.001556 | 0.001143 |
| inline_executor_select.test | RUN | 0.189241 | 0.588147 | 0.492420 | 0.001286 | 0.001504 | 0.001107 |
| inline_or_executor.test | RUN | 0.306668 | 1.724076 | 0.984704 | 0.001294 | 0.001468 | 0.001175 |
| inline_or_executor_select.test | RUN | 0.311626 | 1.725387 | 1.075833 | 0.001228 | 0.001479 | 0.001133 |
| io_context.test | RUN | 0.452683 | 2.585039 | 1.713262 | 0.002107 | 0.002317 | 0.001919 |
| io_context_select.test | RUN | 0.455174 | 2.474844 | 1.714192 | 0.002022 | 0.002177 | 0.001720 |
| io_context_strand.test | RUN | 0.423109 | 2.178766 | 1.583120 | 0.003123 | 0.002325 | 0.001897 |
| io_context_strand_select.test | RUN | 0.432842 | 2.220879 | 1.543128 | 0.001884 | 0.001993 | 0.001894 |
| ip_address.test | LINK | 0.160137 | 0.491645 | 0.434998 | — | — | — |
| ip_address_select.test | LINK | 0.164425 | 0.489850 | 0.444997 | — | — | — |
| ip_address_v4.test | LINK | 0.170769 | 0.515504 | 0.484627 | — | — | — |
| ip_address_v4_select.test | LINK | 0.168052 | 0.524336 | 0.489840 | — | — | — |
| ip_address_v6.test | LINK | 0.198582 | 0.659604 | 0.595577 | — | — | — |
| ip_address_v6_select.test | LINK | 0.207182 | 0.669820 | 0.592774 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.148583 | 0.325384 | 0.389478 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.145606 | 0.327256 | 0.410168 | — | — | — |
| ip_basic_resolver.test | LINK | 0.234556 | 0.460811 | 0.891109 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.247127 | 0.541493 | 0.926073 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.081314 | 0.252087 | 0.254315 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.085626 | 0.247711 | 0.249091 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.151513 | 0.444734 | 0.593063 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.154691 | 0.452630 | 0.577460 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.146158 | 0.452139 | 0.542972 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.142661 | 0.434896 | 0.566683 | — | — | — |
| ip_host_name.test | RUN | 0.149794 | 0.601556 | 0.635856 | 0.001381 | 0.001617 | 0.001527 |
| ip_host_name_select.test | RUN | 0.152583 | 0.602209 | 0.640055 | 0.001319 | 0.001750 | 0.001441 |
| ip_icmp.test | RUN | 0.666330 | 5.791169 | 4.405903 | 0.001422 | 0.001934 | 0.001090 |
| ip_icmp_select.test | RUN | 0.660363 | 5.913097 | 4.315918 | 0.001401 | 0.001940 | 0.001311 |
| ip_multicast.test | RUN | 0.399669 | 2.847695 | 2.416333 | 0.001547 | 0.001866 | 0.001793 |
| ip_multicast_select.test | RUN | 0.409433 | 2.865342 | 2.412977 | 0.001362 | 0.001938 | 0.001820 |
| ip_resolver_query_base.test | LINK | 0.098038 | 0.269041 | 0.280912 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.098158 | 0.259446 | 0.275715 | — | — | — |
| ip_tcp.test | RUN | 1.025178 | 8.794744 | 6.864669 | 0.002070 | 0.002796 | 0.002540 |
| ip_tcp_select.test | RUN | 1.011093 | 9.203451 | 6.674357 | 0.002017 | 0.002620 | 0.002182 |
| ip_udp.test | RUN | 0.787115 | 6.366519 | 4.701252 | 0.001548 | 0.002150 | 0.001856 |
| ip_udp_select.test | RUN | 0.769763 | 6.480250 | 4.545981 | 0.001532 | 0.002292 | 0.001658 |
| ip_unicast.test | RUN | 0.376164 | 2.738905 | 2.206134 | 0.001493 | 0.002076 | 0.001684 |
| ip_unicast_select.test | RUN | 0.361599 | 2.751301 | 2.163800 | 0.001479 | 0.001966 | 0.001622 |
| ip_v6_only.test | RUN | 0.375660 | 2.833222 | 2.279947 | 0.002063 | 0.002054 | 0.001466 |
| ip_v6_only_select.test | RUN | 0.394102 | 2.894028 | 2.248776 | 0.001560 | 0.001934 | 0.001657 |
| is_read_buffered.test | RUN | 0.266990 | 0.881565 | 1.146309 | 0.001361 | 0.001768 | 0.001260 |
| is_read_buffered_select.test | RUN | 0.274678 | 0.853825 | 1.173568 | 0.001297 | 0.001505 | 0.001518 |
| is_write_buffered.test | RUN | 0.264789 | 0.843679 | 1.101333 | 0.001354 | 0.001784 | 0.001578 |
| is_write_buffered_select.test | RUN | 0.271830 | 0.856834 | 1.141346 | 0.001433 | 0.001725 | 0.001524 |
| local_basic_endpoint.test | LINK | 0.146005 | 0.478491 | 0.584551 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.148719 | 0.472156 | 0.583441 | — | — | — |
| local_connect_pair.test | LINK | 0.350391 | 2.660936 | 2.041844 | — | — | — |
| local_connect_pair_select.test | LINK | 0.349679 | 2.655196 | 1.994454 | — | — | — |
| local_datagram_protocol.test | LINK | 0.471047 | 3.506823 | 2.878772 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.459032 | 3.581641 | 2.807486 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.482059 | 3.393717 | 2.906227 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.466248 | 3.454174 | 2.874799 | — | — | — |
| local_stream_protocol.test | LINK | 0.438143 | 3.263485 | 2.721548 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.441355 | 3.328805 | 2.673046 | — | — | — |
| placeholders.test | LINK | 0.089852 | 0.238018 | 0.294282 | — | — | — |
| placeholders_select.test | LINK | 0.088996 | 0.249311 | 0.291526 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.222445 | 0.703802 | 0.853781 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.242438 | 0.749312 | 1.030181 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.230676 | 0.694802 | 0.849256 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.244590 | 0.730331 | 1.050031 | — | — | — |
| posix_descriptor_base.test | LINK | 0.129735 | 0.266997 | 0.292119 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.141273 | 0.262929 | 0.312576 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.639910 | 3.291149 | 2.815095 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.669618 | 3.335399 | 2.875108 | — | — | — |
| prepend.test | RUN | 0.519837 | 2.668960 | 2.222736 | 0.001718 | 0.001788 | 0.001773 |
| prepend_select.test | RUN | 0.531835 | 2.716075 | 2.193777 | 0.001743 | 0.001814 | 0.001614 |
| random_access_file.test | LINK | 0.304813 | 0.628503 | 0.804186 | — | — | — |
| random_access_file_select.test | LINK | 0.314793 | 0.678988 | 0.950210 | — | — | — |
| read.test | RUN | 2.280658 | 17.577573 | 12.348956 | 0.002379 | 0.002252 | 0.002124 |
| read_select.test | RUN | 2.326200 | 17.605399 | 12.305605 | 0.002031 | 0.001992 | 0.002175 |
| read_at.test | RUN | 2.261901 | 25.074585 | 16.711815 | 0.002533 | 0.002664 | 0.002365 |
| read_at_select.test | RUN | 2.239180 | 24.971162 | 16.853995 | 0.002630 | 0.002785 | 0.002340 |
| read_until.test | RUN | 1.049519 | 6.318877 | 4.476532 | 0.001915 | 0.004328 | 0.001882 |
| read_until_select.test | RUN | 1.062450 | 6.381988 | 4.623139 | 0.001956 | 0.002026 | 0.001832 |
| readable_pipe.test | LINK | 0.549380 | 2.718831 | 2.101864 | — | — | — |
| readable_pipe_select.test | LINK | 0.561731 | 2.869165 | 2.214145 | — | — | — |
| recycling_allocator.test | RUN | 0.162008 | 0.381047 | 0.401453 | 0.001648 | 0.001780 | 0.001501 |
| recycling_allocator_select.test | RUN | 0.171103 | 0.385171 | 0.396865 | 0.001499 | 0.001729 | 0.001550 |
| redirect_disposition.test | LINK | 0.700519 | 3.852073 | 3.167954 | — | — | — |
| redirect_disposition_select.test | LINK | 0.718277 | 3.810654 | 3.160861 | — | — | — |
| redirect_error.test | LINK | 0.665767 | 3.232970 | 2.840445 | — | — | — |
| redirect_error_select.test | LINK | 0.656781 | 3.233346 | 2.836137 | — | — | — |
| registered_buffer.test | LINK | 0.169691 | 0.325337 | 0.376103 | — | — | — |
| registered_buffer_select.test | LINK | 0.165550 | 0.316376 | 0.408327 | — | — | — |
| signal_set.test | RUN | 0.555834 | 2.626532 | 2.029771 | 0.001856 | 0.001879 | 0.001696 |
| signal_set_select.test | RUN | 0.577707 | 2.726304 | 2.204987 | 0.001574 | 0.001803 | 0.001688 |
| signal_set_base.test | LINK | 0.160037 | 0.248281 | 0.262335 | — | — | — |
| signal_set_base_select.test | LINK | 0.161133 | 0.249134 | 0.267373 | — | — | — |
| socket_base.test | RUN | 0.685688 | 3.936986 | 3.068230 | 0.002078 | 0.001806 | 0.001922 |
| socket_base_select.test | RUN | 0.687167 | 3.839700 | 3.039456 | 0.002124 | 0.001898 | 0.001848 |
| spawn.test | RUN | 1.159924 | 6.455945 | 5.452530 | 0.001862 | 0.002116 | 0.002165 |
| spawn_select.test | RUN | 1.158777 | 6.416018 | 5.479223 | 0.001656 | 0.002099 | 0.001883 |
| static_thread_pool.test | RUN | 0.341842 | 0.632392 | 0.680528 | 0.001868 | 0.001847 | 0.001713 |
| static_thread_pool_select.test | RUN | 0.358657 | 0.686847 | 0.885364 | 0.001590 | 0.001576 | 0.001633 |
| steady_timer.test | LINK | 0.349253 | 0.699223 | 0.963206 | — | — | — |
| steady_timer_select.test | LINK | 0.350997 | 0.733978 | 1.043637 | — | — | — |
| strand.test | RUN | 0.726053 | 3.628132 | 3.213260 | 0.002431 | 0.002886 | 0.002320 |
| strand_select.test | RUN | 0.720196 | 3.620803 | 3.193761 | 0.002030 | 0.002191 | 0.002154 |
| stream_file.test | LINK | 0.327703 | 0.641017 | 0.736468 | — | — | — |
| stream_file_select.test | LINK | 0.337141 | 0.642154 | 0.919954 | — | — | — |
| streambuf.test | RUN | 0.152489 | 0.402135 | 0.487759 | 0.001419 | 0.001369 | 0.001321 |
| streambuf_select.test | RUN | 0.144742 | 0.348996 | 0.464805 | 0.001432 | 0.001340 | 0.001208 |
| system_timer.test | LINK | 0.476390 | 2.524659 | 1.891902 | — | — | — |
| system_timer_select.test | LINK | 0.472888 | 2.428284 | 1.861074 | — | — | — |
| system_context.test | LINK | 0.213856 | 0.416715 | 0.452051 | — | — | — |
| system_context_select.test | LINK | 0.227958 | 0.444153 | 0.551908 | — | — | — |
| system_executor.test | LINK | 0.286796 | 1.314405 | 0.866202 | — | — | — |
| system_executor_select.test | LINK | 0.296061 | 1.291021 | 0.990622 | — | — | — |
| this_coro.test | LINK | 0.088998 | 0.158414 | 0.167405 | — | — | — |
| this_coro_select.test | LINK | 0.087564 | 0.156053 | 0.169083 | — | — | — |
| thread_pool.test | RUN | 0.340618 | 1.738550 | 1.169486 | 0.002620 | 0.002512 | 0.002342 |
| thread_pool_select.test | RUN | 0.350573 | 1.782120 | 1.276595 | 0.002698 | 0.002456 | 0.002308 |
| time_traits.test | LINK | 0.204508 | 0.328286 | 0.349162 | — | — | — |
| time_traits_select.test | LINK | 0.200308 | 0.328920 | 0.348963 | — | — | — |
| ts_buffer.test | LINK | 0.185287 | 0.388080 | 0.373311 | — | — | — |
| ts_buffer_select.test | LINK | 0.192709 | 0.449969 | 0.372433 | — | — | — |
| ts_executor.test | LINK | 0.269902 | 0.722763 | 0.584544 | — | — | — |
| ts_executor_select.test | LINK | 0.275123 | 0.786245 | 0.710186 | — | — | — |
| ts_internet.test | LINK | 0.285515 | 0.793619 | 0.719870 | — | — | — |
| ts_internet_select.test | LINK | 0.294439 | 0.819001 | 1.000475 | — | — | — |
| ts_io_context.test | LINK | 0.231074 | 0.603499 | 0.692834 | — | — | — |
| ts_io_context_select.test | LINK | 0.243472 | 0.657364 | 0.732168 | — | — | — |
| ts_net.test | LINK | 0.345147 | 0.937783 | 1.392026 | — | — | — |
| ts_net_select.test | LINK | 0.346517 | 0.987871 | 1.410460 | — | — | — |
| ts_netfwd.test | LINK | 0.338952 | 0.937569 | 1.349395 | — | — | — |
| ts_netfwd_select.test | LINK | 0.342751 | 0.980719 | 1.412256 | — | — | — |
| ts_socket.test | LINK | 0.279969 | 0.761364 | 1.070663 | — | — | — |
| ts_socket_select.test | LINK | 0.284065 | 0.773329 | 1.108430 | — | — | — |
| ts_timer.test | LINK | 0.253223 | 0.671385 | 0.936095 | — | — | — |
| ts_timer_select.test | LINK | 0.254458 | 0.702984 | 0.988337 | — | — | — |
| use_awaitable.test | LINK | 0.092975 | 0.233509 | 0.245889 | — | — | — |
| use_awaitable_select.test | LINK | 0.091762 | 0.225697 | 0.281289 | — | — | — |
| wait_traits.test | LINK | 0.088378 | 0.228923 | 0.270183 | — | — | — |
| wait_traits_select.test | LINK | 0.089173 | 0.222208 | 0.266367 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.089794 | 0.225193 | 0.252867 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.091687 | 0.224801 | 0.259126 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.089268 | 0.226824 | 0.257389 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.089947 | 0.230749 | 0.265188 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.088789 | 0.226645 | 0.270012 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.091145 | 0.226484 | 0.269477 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.087863 | 0.221035 | 0.258253 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.092899 | 0.228050 | 0.264371 | — | — | — |
| windows_object_handle.test | LINK | 0.228325 | 0.615075 | 0.691333 | — | — | — |
| windows_object_handle_select.test | LINK | 0.242486 | 0.645625 | 0.895111 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.242693 | 0.647379 | 0.772542 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.315415 | 0.703389 | 0.959588 | — | — | — |
| windows_random_access_handle.test | LINK | 0.325275 | 0.616362 | 0.692310 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.340056 | 0.647704 | 0.885875 | — | — | — |
| windows_stream_handle.test | LINK | 0.322309 | 0.605131 | 0.707490 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.331735 | 0.662003 | 0.897086 | — | — | — |
| writable_pipe.test | LINK | 0.572893 | 2.684559 | 2.211085 | — | — | — |
| writable_pipe_select.test | LINK | 0.587174 | 2.774307 | 2.341944 | — | — | — |
| write.test | RUN | 2.333631 | 14.000667 | 12.385559 | 0.002744 | 0.002387 | 0.002310 |
| write_select.test | RUN | 2.370822 | 14.065413 | 12.468838 | 0.002782 | 0.002480 | 0.002154 |
| write_at.test | RUN | 2.316449 | 21.154150 | 16.067982 | 0.002820 | 0.002433 | 0.002503 |
| write_at_select.test | RUN | 2.351762 | 20.866841 | 16.213456 | 0.002423 | 0.002514 | 0.002510 |
| any_executor.test | RUN | 0.817923 | 6.751965 | 4.860462 | 0.002596 | 0.002100 | 0.002502 |
| blocking.test | RUN | 1.504125 | 8.176031 | 9.869172 | 0.006660 | 0.006151 | 0.006624 |
| blocking_adaptation.test | RUN | 0.767338 | 3.376269 | 4.693278 | 0.003796 | 0.003478 | 0.003591 |
| context_as.test | RUN | 0.458949 | 2.369219 | 1.613571 | 0.001667 | 0.002068 | 0.001949 |
| executor.test | RUN | 0.131481 | 0.240889 | 0.291606 | 0.001746 | 0.001761 | 0.001633 |
| inline_exception_handling.test | RUN | 1.366095 | 6.859962 | 9.784644 | 0.004718 | 0.004540 | 0.004626 |
| invocable_archetype.test | RUN | 0.133378 | 0.244474 | 0.263780 | 0.001816 | 0.002061 | 0.001713 |
| mapping.test | RUN | 1.391077 | 7.326903 | 9.466924 | 0.004730 | 0.004617 | 0.004870 |
| outstanding_work.test | RUN | 0.687475 | 3.121727 | 4.326501 | 0.003738 | 0.003312 | 0.003639 |
| prefer_only.test | RUN | 0.263034 | 1.280225 | 0.990213 | 0.001846 | 0.001740 | 0.001701 |
| relationship.test | RUN | 0.542191 | 3.028227 | 4.315522 | 0.002952 | 0.003705 | 0.003623 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 0.993×, 1.011× | 0.999× |
| clang | 1.000× | 0.997×, 1.003× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001486s | 0.001512s | 0.001381s | byte equality observed |
| any_completion_executor_select.test | 5 | 0.001550s | 0.001513s | 0.001357s | byte equality observed |
| any_completion_handler.test | 10 | 0.001195s | 0.001246s | 0.001076s | byte equality observed |
| any_completion_handler_select.test | 9 | 0.001217s | 0.001237s | 0.001073s | byte equality observed |
| any_io_executor.test | 5 | 0.001490s | 0.001522s | 0.001360s | byte equality observed |
| any_io_executor_select.test | 6 | 0.001486s | 0.001506s | 0.001366s | byte equality observed |
| append.test | 10 | 0.001124s | 0.001132s | 0.001015s | byte equality observed |
| append_select.test | 8 | 0.001113s | 0.001116s | 0.001033s | byte equality observed |
| as_tuple.test | 10 | 0.001213s | 0.001197s | 0.001123s | byte equality observed |
| as_tuple_select.test | 10 | 0.001139s | 0.001153s | 0.001026s | byte equality observed |
| bind_allocator.test | 1 | 0.001633s | 0.001705s | 0.001405s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001347s | 0.001320s | 0.001131s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001154s | 0.001224s | 0.001009s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001008s | 0.000996s | 0.000921s | byte equality observed |
| bind_executor.test | 1 | 0.001609s | 0.001762s | 0.001436s | byte equality observed |
| bind_executor_select.test | 1 | 0.002006s | 0.002066s | 0.001495s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000987s | 0.001073s | 0.000949s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000963s | 0.001009s | 0.000912s | byte equality observed |
| buffer.test | 10 | 0.000934s | 0.000993s | 0.000894s | byte equality observed |
| buffer_select.test | 10 | 0.000925s | 0.000974s | 0.000902s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001234s | 0.001253s | 0.001224s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001191s | 0.001252s | 0.001223s | byte equality observed |
| buffered_stream.test | 10 | 0.001225s | 0.001268s | 0.001244s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001186s | 0.001277s | 0.001165s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001214s | 0.001260s | 0.001191s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001202s | 0.001246s | 0.001157s | byte equality observed |
| buffers_iterator.test | 10 | 0.000921s | 0.000937s | 0.000928s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000894s | 0.000944s | 0.000878s | byte equality observed |
| cancel_after.test | 1 | 0.003104s | 0.003557s | 0.002737s | byte equality observed |
| cancel_after_select.test | 1 | 0.002621s | 0.002751s | 0.002156s | byte equality observed |
| cancel_at.test | 1 | 0.003575s | 0.004106s | 0.003035s | byte equality observed |
| cancel_at_select.test | 1 | 0.003321s | 0.004023s | 0.002762s | byte equality observed |
| co_composed.test | 5 | 0.000942s | 0.001056s | 0.000933s | byte equality observed |
| co_composed_select.test | 7 | 0.000868s | 0.000937s | 0.000854s | byte equality observed |
| compose.test | 1 | 0.001504s | 0.001719s | 0.001559s | byte equality observed |
| compose_select.test | 1 | 0.001263s | 0.001371s | 0.001186s | byte equality observed |
| composed.test | 1 | 0.001979s | 0.002168s | 0.001781s | byte equality observed |
| composed_select.test | 1 | 0.001445s | 0.001754s | 0.001218s | byte equality observed |
| config.test | 10 | 0.001005s | 0.001069s | 0.000971s | byte equality observed |
| config_select.test | 10 | 0.000982s | 0.001022s | 0.000940s | byte equality observed |
| connect_pipe.test | 10 | 0.001019s | 0.001025s | 0.000978s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001002s | 0.001013s | 0.000960s | byte equality observed |
| consign.test | 10 | 0.000982s | 0.001023s | 0.000958s | byte equality observed |
| consign_select.test | 10 | 0.000967s | 0.001001s | 0.000936s | byte equality observed |
| deadline_timer.test | 1 | 0.002312s | 0.002503s | 0.002057s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002062s | 0.002347s | 0.001899s | byte equality observed |
| deferred.test | 10 | 0.000901s | 0.001028s | 0.000928s | byte equality observed |
| deferred_select.test | 10 | 0.000832s | 0.000952s | 0.000869s | byte equality observed |
| disposition.test | 10 | 0.000887s | 0.001007s | 0.000895s | byte equality observed |
| disposition_select.test | 10 | 0.000887s | 0.001000s | 0.000886s | byte equality observed |
| error.test | 10 | 0.000861s | 0.000952s | 0.000861s | byte equality observed |
| error_select.test | 10 | 0.000865s | 0.000949s | 0.000861s | byte equality observed |
| inline_executor.test | 10 | 0.000871s | 0.000932s | 0.000866s | byte equality observed |
| inline_executor_select.test | 10 | 0.000886s | 0.000899s | 0.000858s | byte equality observed |
| inline_or_executor.test | 10 | 0.000884s | 0.000926s | 0.000878s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000892s | 0.000917s | 0.000879s | byte equality observed |
| io_context.test | 1 | 0.001763s | 0.001924s | 0.001714s | byte equality observed |
| io_context_select.test | 1 | 0.002250s | 0.002371s | 0.002002s | byte equality observed |
| io_context_strand.test | 1 | 0.002273s | 0.002396s | 0.002102s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001923s | 0.002103s | 0.001787s | byte equality observed |
| ip_host_name.test | 10 | 0.000928s | 0.000927s | 0.000919s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000862s | 0.000868s | 0.000868s | byte equality observed |
| ip_icmp.test | 10 | 0.000896s | 0.000925s | 0.000882s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000904s | 0.000914s | 0.000871s | byte equality observed |
| ip_multicast.test | 10 | 0.000983s | 0.000996s | 0.000981s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000958s | 0.000967s | 0.000968s | byte equality observed |
| ip_tcp.test | 10 | 0.001368s | 0.001382s | 0.001344s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001314s | 0.001324s | 0.001285s | byte equality observed |
| ip_udp.test | 10 | 0.000998s | 0.001015s | 0.000977s | byte equality observed |
| ip_udp_select.test | 10 | 0.000986s | 0.001008s | 0.000972s | byte equality observed |
| ip_unicast.test | 10 | 0.000972s | 0.000995s | 0.000937s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000951s | 0.000981s | 0.000918s | byte equality observed |
| ip_v6_only.test | 10 | 0.000961s | 0.001000s | 0.000925s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000943s | 0.001005s | 0.000902s | byte equality observed |
| is_read_buffered.test | 10 | 0.000905s | 0.000923s | 0.000852s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000900s | 0.000956s | 0.000844s | byte equality observed |
| is_write_buffered.test | 10 | 0.000936s | 0.000939s | 0.000859s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000940s | 0.000956s | 0.000921s | byte equality observed |
| prepend.test | 10 | 0.001002s | 0.001018s | 0.000972s | byte equality observed |
| prepend_select.test | 10 | 0.000972s | 0.000997s | 0.000946s | byte equality observed |
| read.test | 10 | 0.001345s | 0.001382s | 0.001284s | byte equality observed |
| read_at.test | 10 | 0.001504s | 0.001633s | 0.001406s | byte equality observed |
| read_at_select.test | 10 | 0.001545s | 0.001656s | 0.001414s | byte equality observed |
| read_select.test | 10 | 0.001340s | 0.001396s | 0.001244s | byte equality observed |
| read_until.test | 10 | 0.001115s | 0.001144s | 0.001047s | byte equality observed |
| read_until_select.test | 10 | 0.001087s | 0.001162s | 0.001047s | byte equality observed |
| recycling_allocator.test | 10 | 0.000909s | 0.000963s | 0.000907s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000909s | 0.000970s | 0.000914s | byte equality observed |
| signal_set.test | 10 | 0.000946s | 0.001006s | 0.000896s | byte equality observed |
| signal_set_select.test | 10 | 0.000954s | 0.001000s | 0.000908s | byte equality observed |
| socket_base.test | 10 | 0.001075s | 0.001098s | 0.001032s | byte equality observed |
| socket_base_select.test | 10 | 0.001039s | 0.001079s | 0.000986s | byte equality observed |
| spawn.test | 10 | 0.001156s | 0.001203s | 0.001091s | byte equality observed |
| spawn_select.test | 10 | 0.001127s | 0.001176s | 0.001103s | byte equality observed |
| static_thread_pool.test | 10 | 0.000937s | 0.000944s | 0.000882s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000877s | 0.000932s | 0.000909s | byte equality observed |
| strand.test | 1 | 0.001874s | 0.002001s | 0.001766s | byte equality observed |
| strand_select.test | 1 | 0.001497s | 0.001649s | 0.001499s | byte equality observed |
| streambuf.test | 10 | 0.000958s | 0.000990s | 0.000954s | byte equality observed |
| streambuf_select.test | 10 | 0.000955s | 0.000974s | 0.000919s | byte equality observed |
| thread_pool.test | 10 | 0.002036s | 0.002037s | 0.001934s | byte equality observed |
| thread_pool_select.test | 10 | 0.001999s | 0.002069s | 0.001948s | byte equality observed |
| write.test | 10 | 0.001415s | 0.001443s | 0.001311s | byte equality observed |
| write_at.test | 10 | 0.001492s | 0.001514s | 0.001419s | byte equality observed |
| write_at_select.test | 10 | 0.001469s | 0.001504s | 0.001394s | byte equality observed |
| write_select.test | 10 | 0.001396s | 0.001466s | 0.001352s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
