# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.580348 | 3.446278 | 2.972625 | 0.001866 | 0.001635 | 0.001686 |
| any_completion_executor_select.test | RUN | 0.588783 | 3.424123 | 3.093023 | 0.001768 | 0.001990 | 0.001923 |
| any_completion_handler.test | RUN | 0.593327 | 3.168038 | 2.768091 | 0.001493 | 0.001464 | 0.001495 |
| any_completion_handler_select.test | RUN | 0.608543 | 3.209225 | 2.881263 | 0.001314 | 0.001442 | 0.001431 |
| any_io_executor.test | RUN | 0.602701 | 3.654059 | 3.235335 | 0.001624 | 0.001913 | 0.001922 |
| any_io_executor_select.test | RUN | 0.618202 | 3.598712 | 3.362019 | 0.001844 | 0.001905 | 0.001844 |
| append.test | RUN | 0.517909 | 2.951815 | 2.404375 | 0.001231 | 0.001404 | 0.001407 |
| append_select.test | RUN | 0.519952 | 3.013284 | 2.400524 | 0.001213 | 0.001362 | 0.001242 |
| as_tuple.test | RUN | 0.670639 | 3.547465 | 3.424018 | 0.001405 | 0.001489 | 0.001424 |
| as_tuple_select.test | RUN | 0.673477 | 3.521764 | 3.384272 | 0.001251 | 0.001440 | 0.001302 |
| associated_allocator.test | LINK | 0.128543 | 0.291395 | 0.362376 | — | — | — |
| associated_allocator_select.test | LINK | 0.130108 | 0.292298 | 0.355934 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.142246 | 0.312253 | 0.394113 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.139993 | 0.316975 | 0.393375 | — | — | — |
| associated_executor.test | LINK | 0.206543 | 0.544997 | 0.674068 | — | — | — |
| associated_executor_select.test | LINK | 0.206760 | 0.542666 | 0.665513 | — | — | — |
| associated_immediate_executor.test | LINK | 0.187988 | 0.508948 | 0.589610 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.189807 | 0.504961 | 0.592021 | — | — | — |
| associator.test | LINK | 0.102308 | 0.236949 | 0.300848 | — | — | — |
| associator_select.test | LINK | 0.103148 | 0.240932 | 0.297575 | — | — | — |
| awaitable.test | LINK | 0.101128 | 0.238140 | 0.289649 | — | — | — |
| awaitable_select.test | LINK | 0.102834 | 0.237332 | 0.301107 | — | — | — |
| basic_datagram_socket.test | LINK | 0.326796 | 0.750791 | 1.122943 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.331554 | 0.774221 | 1.144141 | — | — | — |
| basic_deadline_timer.test | LINK | 0.388607 | 0.899922 | 1.279965 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.393126 | 0.910354 | 1.303955 | — | — | — |
| basic_file.test | LINK | 0.105579 | 0.241821 | 0.295965 | — | — | — |
| basic_file_select.test | LINK | 0.103069 | 0.234211 | 0.290647 | — | — | — |
| basic_random_access_file.test | LINK | 0.102544 | 0.240520 | 0.297761 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.103269 | 0.232477 | 0.298828 | — | — | — |
| basic_raw_socket.test | LINK | 0.328669 | 0.764567 | 1.135939 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.331603 | 0.786653 | 1.162807 | — | — | — |
| basic_readable_pipe.test | LINK | 0.312793 | 0.723622 | 0.979634 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.329478 | 0.770861 | 1.204001 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.325470 | 0.764717 | 1.128764 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.330888 | 0.778372 | 1.152440 | — | — | — |
| basic_signal_set.test | LINK | 0.300667 | 0.706540 | 0.892515 | — | — | — |
| basic_signal_set_select.test | LINK | 0.312223 | 0.741138 | 1.094021 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.330199 | 0.771367 | 1.159933 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.336246 | 0.791976 | 1.188172 | — | — | — |
| basic_stream_file.test | LINK | 0.101625 | 0.242417 | 0.294745 | — | — | — |
| basic_stream_file_select.test | LINK | 0.102809 | 0.242010 | 0.298243 | — | — | — |
| basic_stream_socket.test | LINK | 0.332053 | 0.762445 | 1.119232 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.328295 | 0.790296 | 1.168144 | — | — | — |
| basic_streambuf.test | LINK | 0.158315 | 0.348873 | 0.441582 | — | — | — |
| basic_streambuf_select.test | LINK | 0.160165 | 0.348152 | 0.438117 | — | — | — |
| basic_waitable_timer.test | LINK | 0.310521 | 0.715231 | 1.068068 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.312470 | 0.741279 | 1.087893 | — | — | — |
| basic_writable_pipe.test | LINK | 0.312957 | 0.724450 | 0.993698 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.325794 | 0.772874 | 1.196419 | — | — | — |
| bind_allocator.test | RUN | 0.552192 | 2.942572 | 2.662337 | 0.001930 | 0.001853 | 0.001846 |
| bind_allocator_select.test | RUN | 0.557648 | 3.003309 | 2.675605 | 0.001491 | 0.001376 | 0.001343 |
| bind_cancellation_slot.test | RUN | 0.566673 | 2.995671 | 2.706084 | 0.000951 | 0.001153 | 0.001030 |
| bind_cancellation_slot_select.test | RUN | 0.581764 | 2.979170 | 2.608815 | 0.000915 | 0.000939 | 0.001021 |
| bind_executor.test | RUN | 0.378798 | 2.054473 | 1.719237 | 0.001704 | 0.001658 | 0.001732 |
| bind_executor_select.test | RUN | 0.386653 | 2.083916 | 1.708811 | 0.001421 | 0.001425 | 0.001574 |
| bind_immediate_executor.test | RUN | 0.284640 | 1.679146 | 1.102880 | 0.000973 | 0.000993 | 0.001014 |
| bind_immediate_executor_select.test | RUN | 0.294412 | 1.627856 | 1.194964 | 0.000943 | 0.000936 | 0.000989 |
| buffer.test | RUN | 0.185326 | 0.688194 | 0.638430 | 0.000899 | 0.000925 | 0.000997 |
| buffer_select.test | RUN | 0.183996 | 0.682183 | 0.640648 | 0.000907 | 0.000899 | 0.000958 |
| buffer_registration.test | LINK | 0.132048 | 0.336742 | 0.372913 | — | — | — |
| buffer_registration_select.test | LINK | 0.130429 | 0.340346 | 0.371396 | — | — | — |
| buffered_read_stream.test | RUN | 0.660318 | 4.444472 | 3.870767 | 0.001191 | 0.001510 | 0.001662 |
| buffered_read_stream_select.test | RUN | 0.669822 | 4.509726 | 3.694864 | 0.001153 | 0.001514 | 0.001902 |
| buffered_stream.test | RUN | 0.949715 | 7.035612 | 6.662990 | 0.001779 | 0.001547 | 0.001793 |
| buffered_stream_select.test | RUN | 0.967190 | 7.108284 | 6.466397 | 0.001586 | 0.001458 | 0.001842 |
| buffered_write_stream.test | RUN | 1.149990 | 6.152156 | 5.737792 | 0.001813 | 0.001609 | 0.001847 |
| buffered_write_stream_select.test | RUN | 1.156203 | 6.241995 | 5.490911 | 0.001683 | 0.001821 | 0.001521 |
| buffers_iterator.test | RUN | 0.249792 | 0.546867 | 0.912654 | 0.001413 | 0.001095 | 0.001367 |
| buffers_iterator_select.test | RUN | 0.250343 | 0.549459 | 0.907391 | 0.001159 | 0.001106 | 0.001317 |
| cancel_after.test | RUN | 0.897700 | 4.807774 | 4.199558 | 0.003559 | 0.003426 | 0.004043 |
| cancel_after_select.test | RUN | 0.907630 | 4.756646 | 4.157633 | 0.002970 | 0.002936 | 0.003449 |
| cancel_at.test | RUN | 0.785723 | 4.364451 | 4.104400 | 0.003240 | 0.002846 | 0.003246 |
| cancel_at_select.test | RUN | 0.786113 | 4.277848 | 4.070259 | 0.002944 | 0.002929 | 0.003194 |
| cancellation_signal.test | LINK | 0.090672 | 0.203854 | 0.241588 | — | — | — |
| cancellation_signal_select.test | LINK | 0.091411 | 0.200500 | 0.276209 | — | — | — |
| cancellation_state.test | LINK | 0.091919 | 0.199286 | 0.361510 | — | — | — |
| cancellation_state_select.test | LINK | 0.090768 | 0.199425 | 0.375381 | — | — | — |
| cancellation_type.test | LINK | 0.107475 | 0.158106 | 0.299385 | — | — | — |
| cancellation_type_select.test | LINK | 0.104404 | 0.155124 | 0.299369 | — | — | — |
| co_composed.test | RUN | 0.106916 | 0.157480 | 0.303756 | 0.001239 | 0.000898 | 0.001497 |
| co_composed_select.test | RUN | 0.104569 | 0.156335 | 0.299638 | 0.001154 | 0.001107 | 0.001167 |
| co_spawn.test | LINK | 0.105933 | 0.182712 | 0.294060 | — | — | — |
| co_spawn_select.test | LINK | 0.103425 | 0.234157 | 0.299018 | — | — | — |
| completion_condition.test | LINK | 0.139939 | 0.367380 | 0.402236 | — | — | — |
| completion_condition_select.test | LINK | 0.140590 | 0.364068 | 0.397828 | — | — | — |
| compose.test | RUN | 0.703338 | 3.724104 | 3.462768 | 0.001830 | 0.001726 | 0.002093 |
| compose_select.test | RUN | 0.707366 | 3.662772 | 3.423390 | 0.001644 | 0.001694 | 0.001528 |
| composed.test | RUN | 0.702769 | 3.665863 | 3.333122 | 0.001558 | 0.001605 | 0.001356 |
| composed_select.test | RUN | 0.707861 | 3.618668 | 3.310279 | 0.001328 | 0.001382 | 0.001594 |
| config.test | RUN | 0.390682 | 2.431409 | 1.440529 | 0.001495 | 0.001387 | 0.001302 |
| config_select.test | RUN | 0.401359 | 2.454227 | 1.597457 | 0.001455 | 0.001254 | 0.001489 |
| connect.test | LINK | 1.289843 | 7.856622 | 7.034151 | — | — | — |
| connect_select.test | LINK | 1.279685 | 7.895361 | 7.052210 | — | — | — |
| connect_pipe.test | RUN | 0.598211 | 2.996665 | 2.631770 | 0.001548 | 0.001281 | 0.001564 |
| connect_pipe_select.test | RUN | 0.613359 | 3.082730 | 2.813040 | 0.001452 | 0.001406 | 0.001460 |
| consign.test | RUN | 0.522665 | 2.935073 | 2.437911 | 0.001381 | 0.001293 | 0.001458 |
| consign_select.test | RUN | 0.465303 | 2.981582 | 2.450183 | 0.001280 | 0.001292 | 0.001361 |
| coroutine.test | LINK | 0.105834 | 0.282859 | 0.331174 | — | — | — |
| coroutine_select.test | LINK | 0.114344 | 0.283952 | 0.343364 | — | — | — |
| deadline_timer.test | RUN | 0.757889 | 3.839339 | 3.468303 | 0.002649 | 0.002828 | 0.003377 |
| deadline_timer_select.test | RUN | 0.756639 | 3.779016 | 3.464695 | 0.002840 | 0.002870 | 0.002973 |
| deferred.test | RUN | 0.116173 | 0.263240 | 0.331341 | 0.001250 | 0.001394 | 0.001332 |
| deferred_select.test | RUN | 0.122037 | 0.262353 | 0.328428 | 0.001250 | 0.001354 | 0.001370 |
| detached.test | LINK | 0.133812 | 0.290944 | 0.364777 | — | — | — |
| detached_select.test | LINK | 0.131473 | 0.290648 | 0.364953 | — | — | — |
| disposition.test | RUN | 0.161291 | 0.700940 | 0.678297 | 0.000922 | 0.001277 | 0.001563 |
| disposition_select.test | RUN | 0.144114 | 0.695193 | 0.682214 | 0.000935 | 0.001272 | 0.001319 |
| error.test | RUN | 0.116245 | 0.670539 | 0.622074 | 0.000923 | 0.001304 | 0.001307 |
| error_select.test | RUN | 0.117066 | 0.668134 | 0.594220 | 0.000906 | 0.001259 | 0.001425 |
| file_base.test | LINK | 0.144384 | 0.548216 | 0.656607 | — | — | — |
| file_base_select.test | LINK | 0.143513 | 0.545488 | 0.542628 | — | — | — |
| fwd_first.test | LINK | 0.334139 | 0.873352 | 1.172945 | — | — | — |
| fwd_last.test | LINK | 0.332415 | 0.799090 | 1.164725 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.122493 | 0.315047 | 0.418088 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.121011 | 0.310658 | 0.412772 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.563909 | 2.971816 | 2.471617 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.554832 | 3.045152 | 2.431906 | — | — | — |
| generic_raw_protocol.test | LINK | 0.563162 | 2.966238 | 2.470635 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.555796 | 3.037769 | 2.423874 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.486671 | 2.503444 | 2.088326 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.481181 | 2.531559 | 2.066043 | — | — | — |
| generic_stream_protocol.test | LINK | 0.513667 | 2.694682 | 2.254629 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.510681 | 2.737776 | 2.249382 | — | — | — |
| high_resolution_timer.test | LINK | 0.211864 | 0.472168 | 0.658294 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.215212 | 0.479036 | 0.666050 | — | — | — |
| immediate.test | LINK | 0.144984 | 0.360229 | 0.405809 | — | — | — |
| immediate_select.test | LINK | 0.142947 | 0.362805 | 0.400678 | — | — | — |
| inline_executor.test | RUN | 0.179601 | 0.571197 | 0.607782 | 0.000921 | 0.000926 | 0.000931 |
| inline_executor_select.test | RUN | 0.179590 | 0.568008 | 0.598733 | 0.000984 | 0.000946 | 0.000883 |
| inline_or_executor.test | RUN | 0.310387 | 1.741198 | 1.218434 | 0.000964 | 0.000967 | 0.000959 |
| inline_or_executor_select.test | RUN | 0.315805 | 1.769787 | 1.314009 | 0.000909 | 0.000918 | 0.000939 |
| io_context.test | RUN | 0.465420 | 2.670923 | 2.133344 | 0.001891 | 0.001862 | 0.001957 |
| io_context_select.test | RUN | 0.471243 | 2.613484 | 2.110058 | 0.001727 | 0.001807 | 0.001581 |
| io_context_strand.test | RUN | 0.422408 | 2.242238 | 1.868311 | 0.001739 | 0.001727 | 0.001901 |
| io_context_strand_select.test | RUN | 0.425396 | 2.208120 | 1.847999 | 0.001485 | 0.001516 | 0.001752 |
| ip_address.test | LINK | 0.146111 | 0.508577 | 0.511998 | — | — | — |
| ip_address_select.test | LINK | 0.146013 | 0.504271 | 0.512961 | — | — | — |
| ip_address_v4.test | LINK | 0.151454 | 0.534169 | 0.805279 | — | — | — |
| ip_address_v4_select.test | LINK | 0.151069 | 0.534361 | 0.829100 | — | — | — |
| ip_address_v6.test | LINK | 0.187596 | 0.704978 | 1.097558 | — | — | — |
| ip_address_v6_select.test | LINK | 0.188188 | 0.703151 | 1.118325 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.127470 | 0.334208 | 0.719491 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.127512 | 0.331431 | 0.705832 | — | — | — |
| ip_basic_resolver.test | LINK | 0.212622 | 0.487473 | 1.086905 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.215769 | 0.600719 | 1.096588 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.070676 | 0.241361 | 0.300264 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.070103 | 0.239224 | 0.299040 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.127769 | 0.490876 | 0.685465 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.127671 | 0.491065 | 0.691486 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.122596 | 0.471142 | 0.656445 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.122684 | 0.461702 | 0.651128 | — | — | — |
| ip_host_name.test | RUN | 0.133114 | 0.640859 | 0.753851 | 0.000939 | 0.001386 | 0.001432 |
| ip_host_name_select.test | RUN | 0.133107 | 0.649498 | 0.756478 | 0.000892 | 0.001354 | 0.001245 |
| ip_icmp.test | RUN | 0.700678 | 6.255307 | 5.077330 | 0.000888 | 0.001283 | 0.001511 |
| ip_icmp_select.test | RUN | 0.691435 | 6.352718 | 4.954503 | 0.000936 | 0.001357 | 0.001211 |
| ip_multicast.test | RUN | 0.395184 | 3.113027 | 2.804928 | 0.001081 | 0.001440 | 0.001336 |
| ip_multicast_select.test | RUN | 0.402125 | 3.088629 | 2.776267 | 0.001017 | 0.001302 | 0.001366 |
| ip_resolver_query_base.test | LINK | 0.084258 | 0.255432 | 0.314712 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.083982 | 0.258235 | 0.314458 | — | — | — |
| ip_tcp.test | RUN | 1.055294 | 9.190977 | 7.938750 | 0.001199 | 0.001681 | 0.001851 |
| ip_tcp_select.test | RUN | 1.040110 | 9.590588 | 7.668063 | 0.001269 | 0.001866 | 0.001733 |
| ip_udp.test | RUN | 0.751687 | 6.514998 | 5.499959 | 0.001055 | 0.001416 | 0.001540 |
| ip_udp_select.test | RUN | 0.739735 | 6.654965 | 5.370319 | 0.001086 | 0.001470 | 0.001489 |
| ip_unicast.test | RUN | 0.356886 | 2.840830 | 2.491879 | 0.001053 | 0.001322 | 0.001472 |
| ip_unicast_select.test | RUN | 0.359586 | 2.813737 | 2.450814 | 0.000957 | 0.001346 | 0.001342 |
| ip_v6_only.test | RUN | 0.370203 | 2.901359 | 2.508717 | 0.001040 | 0.001303 | 0.001315 |
| ip_v6_only_select.test | RUN | 0.373748 | 2.974083 | 2.509083 | 0.000969 | 0.001273 | 0.001320 |
| is_read_buffered.test | RUN | 0.249728 | 0.846849 | 1.289590 | 0.000922 | 0.001252 | 0.001183 |
| is_read_buffered_select.test | RUN | 0.252136 | 0.860705 | 1.308813 | 0.000851 | 0.001266 | 0.001242 |
| is_write_buffered.test | RUN | 0.249191 | 0.856484 | 1.270037 | 0.000896 | 0.001314 | 0.001360 |
| is_write_buffered_select.test | RUN | 0.252936 | 0.853994 | 1.322283 | 0.000891 | 0.001303 | 0.001264 |
| local_basic_endpoint.test | LINK | 0.123617 | 0.473995 | 0.665328 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.122338 | 0.473707 | 0.663999 | — | — | — |
| local_connect_pair.test | LINK | 0.340478 | 2.870797 | 2.356714 | — | — | — |
| local_connect_pair_select.test | LINK | 0.342323 | 2.807325 | 2.326343 | — | — | — |
| local_datagram_protocol.test | LINK | 0.472387 | 3.764209 | 3.334321 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.475372 | 3.761647 | 3.290675 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.488978 | 3.676350 | 3.342248 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.485538 | 3.715767 | 3.333956 | — | — | — |
| local_stream_protocol.test | LINK | 0.446637 | 3.481813 | 3.182616 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.450846 | 3.493013 | 3.155196 | — | — | — |
| placeholders.test | LINK | 0.078277 | 0.253336 | 0.332961 | — | — | — |
| placeholders_select.test | LINK | 0.076974 | 0.252721 | 0.327433 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.214880 | 0.711351 | 0.983255 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.222806 | 0.752986 | 1.189548 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.216892 | 0.721521 | 0.983759 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.224161 | 0.747800 | 1.184381 | — | — | — |
| posix_descriptor_base.test | LINK | 0.084494 | 0.272354 | 0.322626 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.083896 | 0.266252 | 0.323222 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.456788 | 3.557967 | 3.140076 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.463952 | 3.575384 | 3.194034 | — | — | — |
| prepend.test | RUN | 0.439096 | 2.876744 | 2.443624 | 0.001358 | 0.001422 | 0.001513 |
| prepend_select.test | RUN | 0.479007 | 2.900342 | 2.450364 | 0.001373 | 0.001182 | 0.001437 |
| random_access_file.test | LINK | 0.297928 | 0.639435 | 0.789253 | — | — | — |
| random_access_file_select.test | LINK | 0.312094 | 0.694275 | 1.004000 | — | — | — |
| read.test | RUN | 2.619781 | 18.103667 | 14.242037 | 0.002231 | 0.001715 | 0.001701 |
| read_select.test | RUN | 2.629792 | 17.958985 | 14.428563 | 0.001776 | 0.001758 | 0.001897 |
| read_at.test | RUN | 2.554780 | 23.231609 | 19.078321 | 0.002455 | 0.002134 | 0.002166 |
| read_at_select.test | RUN | 2.568963 | 23.139116 | 19.155550 | 0.002254 | 0.002120 | 0.002142 |
| read_until.test | RUN | 1.161624 | 7.079045 | 5.417103 | 0.001679 | 0.001331 | 0.001511 |
| read_until_select.test | RUN | 1.169756 | 7.098318 | 5.596765 | 0.001652 | 0.001387 | 0.001423 |
| readable_pipe.test | LINK | 0.545079 | 2.870203 | 2.444468 | — | — | — |
| readable_pipe_select.test | LINK | 0.561372 | 3.014379 | 2.585759 | — | — | — |
| recycling_allocator.test | RUN | 0.159943 | 0.401727 | 0.477991 | 0.001250 | 0.001192 | 0.001411 |
| recycling_allocator_select.test | RUN | 0.160662 | 0.408454 | 0.476349 | 0.001145 | 0.001305 | 0.001170 |
| redirect_disposition.test | LINK | 0.720400 | 4.025719 | 3.720811 | — | — | — |
| redirect_disposition_select.test | LINK | 0.726892 | 4.022362 | 3.693812 | — | — | — |
| redirect_error.test | LINK | 0.649009 | 3.356261 | 3.259621 | — | — | — |
| redirect_error_select.test | LINK | 0.654458 | 3.292608 | 3.236978 | — | — | — |
| registered_buffer.test | LINK | 0.148786 | 0.332856 | 0.443956 | — | — | — |
| registered_buffer_select.test | LINK | 0.154675 | 0.331661 | 0.428314 | — | — | — |
| signal_set.test | RUN | 0.526740 | 2.840531 | 2.287422 | 0.001362 | 0.001269 | 0.001342 |
| signal_set_select.test | RUN | 0.545815 | 2.925690 | 2.460354 | 0.001498 | 0.001396 | 0.001225 |
| signal_set_base.test | LINK | 0.124743 | 0.254885 | 0.314468 | — | — | — |
| signal_set_base_select.test | LINK | 0.125039 | 0.253567 | 0.308229 | — | — | — |
| socket_base.test | RUN | 0.682822 | 4.108912 | 3.429727 | 0.001567 | 0.001370 | 0.001307 |
| socket_base_select.test | RUN | 0.687989 | 3.985354 | 3.426261 | 0.001517 | 0.001482 | 0.001452 |
| spawn.test | RUN | 1.163782 | 6.837898 | 5.988840 | 0.001619 | 0.001376 | 0.001610 |
| spawn_select.test | RUN | 1.172359 | 6.777870 | 5.941119 | 0.001526 | 0.001456 | 0.001531 |
| static_thread_pool.test | RUN | 0.287623 | 0.625103 | 0.766832 | 0.001204 | 0.000880 | 0.001337 |
| static_thread_pool_select.test | RUN | 0.299778 | 0.681281 | 0.994326 | 0.001242 | 0.001148 | 0.001208 |
| steady_timer.test | LINK | 0.324875 | 0.706912 | 1.086892 | — | — | — |
| steady_timer_select.test | LINK | 0.328101 | 0.731757 | 1.100000 | — | — | — |
| strand.test | RUN | 0.714435 | 3.825110 | 3.534398 | 0.002139 | 0.002075 | 0.002103 |
| strand_select.test | RUN | 0.723719 | 3.799706 | 3.491450 | 0.001892 | 0.001881 | 0.001933 |
| stream_file.test | LINK | 0.298440 | 0.647881 | 0.817245 | — | — | — |
| stream_file_select.test | LINK | 0.312669 | 0.645032 | 1.023143 | — | — | — |
| streambuf.test | RUN | 0.187284 | 0.363687 | 0.551181 | 0.000930 | 0.000896 | 0.000860 |
| streambuf_select.test | RUN | 0.189237 | 0.362063 | 0.550941 | 0.000975 | 0.000921 | 0.001348 |
| system_timer.test | LINK | 0.460432 | 2.468106 | 2.117437 | — | — | — |
| system_timer_select.test | LINK | 0.466289 | 2.423639 | 2.022632 | — | — | — |
| system_context.test | LINK | 0.192241 | 0.414646 | 0.473264 | — | — | — |
| system_context_select.test | LINK | 0.199415 | 0.443856 | 0.586088 | — | — | — |
| system_executor.test | LINK | 0.265594 | 1.432003 | 0.953454 | — | — | — |
| system_executor_select.test | LINK | 0.276514 | 1.404445 | 1.051126 | — | — | — |
| this_coro.test | LINK | 0.071880 | 0.159992 | 0.183029 | — | — | — |
| this_coro_select.test | LINK | 0.074026 | 0.163164 | 0.185588 | — | — | — |
| thread_pool.test | RUN | 0.313748 | 1.820760 | 1.239894 | 0.001660 | 0.001611 | 0.001560 |
| thread_pool_select.test | RUN | 0.324829 | 1.849078 | 1.342444 | 0.001619 | 0.001598 | 0.001488 |
| time_traits.test | LINK | 0.161689 | 0.328441 | 0.374334 | — | — | — |
| time_traits_select.test | LINK | 0.162297 | 0.353049 | 0.372481 | — | — | — |
| ts_buffer.test | LINK | 0.156967 | 0.512154 | 0.393959 | — | — | — |
| ts_buffer_select.test | LINK | 0.157919 | 0.532130 | 0.402084 | — | — | — |
| ts_executor.test | LINK | 0.226292 | 0.790245 | 0.631169 | — | — | — |
| ts_executor_select.test | LINK | 0.239637 | 0.832485 | 0.760944 | — | — | — |
| ts_internet.test | LINK | 0.247628 | 0.862028 | 0.859610 | — | — | — |
| ts_internet_select.test | LINK | 0.254131 | 0.877448 | 1.183025 | — | — | — |
| ts_io_context.test | LINK | 0.201495 | 0.656179 | 0.766729 | — | — | — |
| ts_io_context_select.test | LINK | 0.209180 | 0.687383 | 0.979374 | — | — | — |
| ts_net.test | LINK | 0.292920 | 1.026855 | 1.546507 | — | — | — |
| ts_net_select.test | LINK | 0.301021 | 1.060230 | 1.564755 | — | — | — |
| ts_netfwd.test | LINK | 0.295670 | 1.030222 | 1.560684 | — | — | — |
| ts_netfwd_select.test | LINK | 0.298661 | 1.061349 | 1.581061 | — | — | — |
| ts_socket.test | LINK | 0.245421 | 0.800569 | 1.195580 | — | — | — |
| ts_socket_select.test | LINK | 0.244444 | 0.820023 | 1.230442 | — | — | — |
| ts_timer.test | LINK | 0.211990 | 0.726568 | 1.029202 | — | — | — |
| ts_timer_select.test | LINK | 0.216666 | 0.750471 | 1.056812 | — | — | — |
| use_awaitable.test | LINK | 0.070945 | 0.241971 | 0.290327 | — | — | — |
| use_awaitable_select.test | LINK | 0.073005 | 0.240867 | 0.292654 | — | — | — |
| wait_traits.test | LINK | 0.072082 | 0.246179 | 0.287797 | — | — | — |
| wait_traits_select.test | LINK | 0.072391 | 0.242062 | 0.287160 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.073132 | 0.238914 | 0.286387 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.071562 | 0.239039 | 0.286872 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.071535 | 0.240414 | 0.289511 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.070831 | 0.239597 | 0.288584 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.071269 | 0.240768 | 0.291533 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.072091 | 0.242853 | 0.291691 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.070942 | 0.242253 | 0.291716 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.073099 | 0.232680 | 0.282182 | — | — | — |
| windows_object_handle.test | LINK | 0.204299 | 0.661307 | 0.777905 | — | — | — |
| windows_object_handle_select.test | LINK | 0.211541 | 0.694660 | 0.973210 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.210244 | 0.682714 | 0.853700 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.216448 | 0.733717 | 1.058601 | — | — | — |
| windows_random_access_handle.test | LINK | 0.198986 | 0.648340 | 0.787015 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.208120 | 0.702196 | 1.003080 | — | — | — |
| windows_stream_handle.test | LINK | 0.200431 | 0.643974 | 0.790742 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.209531 | 0.696199 | 0.982863 | — | — | — |
| writable_pipe.test | LINK | 0.372775 | 2.941283 | 2.542464 | — | — | — |
| writable_pipe_select.test | LINK | 0.442291 | 3.071848 | 2.640066 | — | — | — |
| write.test | RUN | 2.549638 | 15.133778 | 13.686646 | 0.001957 | 0.001698 | 0.001816 |
| write_select.test | RUN | 2.575442 | 15.187370 | 13.831471 | 0.001772 | 0.001862 | 0.001673 |
| write_at.test | RUN | 2.536889 | 20.345521 | 17.393904 | 0.002100 | 0.001968 | 0.001904 |
| write_at_select.test | RUN | 2.544277 | 20.270819 | 17.616281 | 0.002214 | 0.002126 | 0.002027 |
| any_executor.test | RUN | 0.838612 | 6.537922 | 5.679050 | 0.001554 | 0.001456 | 0.001513 |
| blocking.test | RUN | 1.555968 | 8.874100 | 11.413046 | 0.003427 | 0.003123 | 0.003505 |
| blocking_adaptation.test | RUN | 0.771323 | 3.816096 | 5.090445 | 0.001958 | 0.001924 | 0.002086 |
| context_as.test | RUN | 0.439969 | 2.647460 | 1.738460 | 0.001242 | 0.001442 | 0.001413 |
| executor.test | RUN | 0.111429 | 0.248487 | 0.304996 | 0.001249 | 0.001335 | 0.001307 |
| inline_exception_handling.test | RUN | 1.420294 | 8.363330 | 11.307838 | 0.002332 | 0.002287 | 0.002341 |
| invocable_archetype.test | RUN | 0.107166 | 0.239930 | 0.309624 | 0.001240 | 0.001248 | 0.001191 |
| mapping.test | RUN | 1.496540 | 8.056203 | 11.109260 | 0.002415 | 0.002408 | 0.002437 |
| outstanding_work.test | RUN | 0.711146 | 3.558873 | 4.945828 | 0.002158 | 0.002202 | 0.002136 |
| prefer_only.test | RUN | 0.244768 | 1.386888 | 1.102003 | 0.001433 | 0.001338 | 0.001189 |
| relationship.test | RUN | 0.568643 | 3.456056 | 4.710200 | 0.001542 | 0.002104 | 0.002118 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.996×, 1.006× | 0.987× |
| clang | 0.998× | 0.985×, 1.011× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 9 | 0.001209s | 0.001182s | 0.001220s | byte equality observed |
| any_completion_executor_select.test | 5 | 0.001202s | 0.001180s | 0.001211s | byte equality observed |
| any_completion_handler.test | 8 | 0.000987s | 0.000971s | 0.001014s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001001s | 0.000993s | 0.000990s | byte equality observed |
| any_io_executor.test | 10 | 0.001184s | 0.001162s | 0.001210s | byte equality observed |
| any_io_executor_select.test | 6 | 0.001172s | 0.001104s | 0.001183s | byte equality observed |
| append.test | 10 | 0.000946s | 0.000968s | 0.000952s | byte equality observed |
| append_select.test | 10 | 0.000941s | 0.000938s | 0.000933s | byte equality observed |
| as_tuple.test | 10 | 0.001012s | 0.001015s | 0.001014s | byte equality observed |
| as_tuple_select.test | 10 | 0.000959s | 0.000933s | 0.000952s | byte equality observed |
| bind_allocator.test | 1 | 0.001439s | 0.001436s | 0.001420s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001179s | 0.001119s | 0.001161s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000862s | 0.000873s | 0.000872s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000783s | 0.000787s | 0.000782s | byte equality observed |
| bind_executor.test | 1 | 0.001444s | 0.001459s | 0.001469s | byte equality observed |
| bind_executor_select.test | 1 | 0.001684s | 0.001718s | 0.001716s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000881s | 0.000917s | 0.000891s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000867s | 0.000855s | 0.000861s | byte equality observed |
| buffer.test | 10 | 0.000820s | 0.000820s | 0.000798s | byte equality observed |
| buffer_select.test | 10 | 0.000809s | 0.000799s | 0.000811s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001003s | 0.001011s | 0.000997s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.000970s | 0.001001s | 0.000998s | byte equality observed |
| buffered_stream.test | 10 | 0.000995s | 0.000997s | 0.000975s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000996s | 0.001006s | 0.000957s | byte equality observed |
| buffered_write_stream.test | 10 | 0.000998s | 0.001010s | 0.000964s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000963s | 0.000996s | 0.000960s | byte equality observed |
| buffers_iterator.test | 10 | 0.000789s | 0.000786s | 0.000775s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000768s | 0.000804s | 0.000745s | byte equality observed |
| cancel_after.test | 1 | 0.002966s | 0.002842s | 0.003270s | byte equality observed |
| cancel_after_select.test | 1 | 0.002543s | 0.002381s | 0.002592s | byte equality observed |
| cancel_at.test | 1 | 0.003144s | 0.002940s | 0.003394s | byte equality observed |
| cancel_at_select.test | 1 | 0.003190s | 0.002843s | 0.003233s | byte equality observed |
| co_composed.test | 10 | 0.000837s | 0.000871s | 0.000840s | byte equality observed |
| co_composed_select.test | 10 | 0.000768s | 0.000789s | 0.000763s | byte equality observed |
| compose.test | 1 | 0.001419s | 0.001404s | 0.001486s | byte equality observed |
| compose_select.test | 1 | 0.001189s | 0.001172s | 0.001220s | byte equality observed |
| composed.test | 1 | 0.001720s | 0.001623s | 0.001777s | byte equality observed |
| composed_select.test | 1 | 0.001331s | 0.001322s | 0.001373s | byte equality observed |
| config.test | 10 | 0.000895s | 0.000897s | 0.000900s | byte equality observed |
| config_select.test | 10 | 0.000887s | 0.000865s | 0.000874s | byte equality observed |
| connect_pipe.test | 10 | 0.000871s | 0.000877s | 0.000860s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000883s | 0.000860s | 0.000858s | byte equality observed |
| consign.test | 10 | 0.000867s | 0.000850s | 0.000866s | byte equality observed |
| consign_select.test | 10 | 0.000819s | 0.000816s | 0.000831s | byte equality observed |
| deadline_timer.test | 1 | 0.002156s | 0.002120s | 0.002437s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001870s | 0.001831s | 0.001953s | byte equality observed |
| deferred.test | 10 | 0.000810s | 0.000784s | 0.000825s | byte equality observed |
| deferred_select.test | 10 | 0.000722s | 0.000717s | 0.000746s | byte equality observed |
| disposition.test | 10 | 0.000776s | 0.000756s | 0.000782s | byte equality observed |
| disposition_select.test | 10 | 0.000774s | 0.000753s | 0.000780s | byte equality observed |
| error.test | 10 | 0.000760s | 0.000754s | 0.000739s | byte equality observed |
| error_select.test | 10 | 0.000756s | 0.000742s | 0.000759s | byte equality observed |
| inline_executor.test | 10 | 0.000758s | 0.000736s | 0.000758s | byte equality observed |
| inline_executor_select.test | 10 | 0.000761s | 0.000759s | 0.000755s | byte equality observed |
| inline_or_executor.test | 10 | 0.000763s | 0.000768s | 0.000759s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000770s | 0.000749s | 0.000759s | byte equality observed |
| io_context.test | 1 | 0.001729s | 0.001680s | 0.001838s | byte equality observed |
| io_context_select.test | 1 | 0.002082s | 0.001995s | 0.002158s | byte equality observed |
| io_context_strand.test | 1 | 0.002054s | 0.002020s | 0.002104s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001727s | 0.001700s | 0.001752s | byte equality observed |
| ip_host_name.test | 10 | 0.000828s | 0.000824s | 0.000815s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000746s | 0.000734s | 0.000742s | byte equality observed |
| ip_icmp.test | 10 | 0.000763s | 0.000776s | 0.000762s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000768s | 0.000776s | 0.000758s | byte equality observed |
| ip_multicast.test | 10 | 0.000840s | 0.000842s | 0.000827s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000815s | 0.000811s | 0.000806s | byte equality observed |
| ip_tcp.test | 10 | 0.001032s | 0.001033s | 0.001031s | byte equality observed |
| ip_tcp_select.test | 10 | 0.000993s | 0.000986s | 0.000985s | byte equality observed |
| ip_udp.test | 10 | 0.000842s | 0.000839s | 0.000828s | byte equality observed |
| ip_udp_select.test | 10 | 0.000837s | 0.000831s | 0.000828s | byte equality observed |
| ip_unicast.test | 10 | 0.000804s | 0.000805s | 0.000788s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000791s | 0.000803s | 0.000785s | byte equality observed |
| ip_v6_only.test | 10 | 0.000800s | 0.000799s | 0.000791s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000788s | 0.000793s | 0.000779s | byte equality observed |
| is_read_buffered.test | 10 | 0.000733s | 0.000721s | 0.000738s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000729s | 0.000716s | 0.000738s | byte equality observed |
| is_write_buffered.test | 10 | 0.000743s | 0.000718s | 0.000733s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000735s | 0.000715s | 0.000737s | byte equality observed |
| prepend.test | 10 | 0.000792s | 0.000793s | 0.000789s | byte equality observed |
| prepend_select.test | 10 | 0.000775s | 0.000768s | 0.000775s | byte equality observed |
| read.test | 10 | 0.001095s | 0.001112s | 0.001056s | byte equality observed |
| read_at.test | 10 | 0.001311s | 0.001417s | 0.001293s | byte equality observed |
| read_at_select.test | 10 | 0.001326s | 0.001423s | 0.001292s | byte equality observed |
| read_select.test | 10 | 0.001134s | 0.001146s | 0.001055s | byte equality observed |
| read_until.test | 10 | 0.000955s | 0.000950s | 0.000871s | byte equality observed |
| read_until_select.test | 10 | 0.000961s | 0.000940s | 0.000877s | byte equality observed |
| recycling_allocator.test | 10 | 0.000804s | 0.000783s | 0.000735s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000781s | 0.000791s | 0.000758s | byte equality observed |
| signal_set.test | 10 | 0.000831s | 0.000813s | 0.000817s | byte equality observed |
| signal_set_select.test | 10 | 0.000818s | 0.000823s | 0.000823s | byte equality observed |
| socket_base.test | 10 | 0.000878s | 0.000881s | 0.000895s | byte equality observed |
| socket_base_select.test | 10 | 0.000877s | 0.000872s | 0.000855s | byte equality observed |
| spawn.test | 10 | 0.000952s | 0.000951s | 0.000980s | byte equality observed |
| spawn_select.test | 10 | 0.000946s | 0.000962s | 0.000946s | byte equality observed |
| static_thread_pool.test | 10 | 0.000792s | 0.000788s | 0.000799s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000771s | 0.000762s | 0.000767s | byte equality observed |
| strand.test | 1 | 0.001665s | 0.001631s | 0.001694s | byte equality observed |
| strand_select.test | 1 | 0.001390s | 0.001394s | 0.001405s | byte equality observed |
| streambuf.test | 10 | 0.000845s | 0.000883s | 0.000860s | byte equality observed |
| streambuf_select.test | 10 | 0.000813s | 0.000841s | 0.000814s | byte equality observed |
| thread_pool.test | 10 | 0.001538s | 0.001543s | 0.001573s | byte equality observed |
| thread_pool_select.test | 10 | 0.001523s | 0.001500s | 0.001546s | byte equality observed |
| write.test | 10 | 0.001186s | 0.001135s | 0.001153s | byte equality observed |
| write_at.test | 10 | 0.001304s | 0.001272s | 0.001280s | byte equality observed |
| write_at_select.test | 10 | 0.001272s | 0.001283s | 0.001253s | byte equality observed |
| write_select.test | 10 | 0.001190s | 0.001147s | 0.001132s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
