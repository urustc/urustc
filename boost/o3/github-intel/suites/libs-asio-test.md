# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.525725 | 3.410751 | 2.869582 | 0.001652 | 0.001686 | 0.001836 |
| any_completion_executor_select.test | RUN | 0.544283 | 3.411308 | 3.055802 | 0.001654 | 0.001852 | 0.001487 |
| any_completion_handler.test | RUN | 0.596960 | 3.104966 | 2.638671 | 0.001497 | 0.001287 | 0.001417 |
| any_completion_handler_select.test | RUN | 0.609482 | 3.168668 | 2.802416 | 0.001338 | 0.001349 | 0.001195 |
| any_io_executor.test | RUN | 0.565647 | 3.595884 | 3.143430 | 0.001575 | 0.001528 | 0.001810 |
| any_io_executor_select.test | RUN | 0.570803 | 3.573752 | 3.263165 | 0.001774 | 0.001713 | 0.001638 |
| append.test | RUN | 0.517400 | 2.908369 | 2.345630 | 0.001238 | 0.001298 | 0.001141 |
| append_select.test | RUN | 0.529360 | 2.941544 | 2.342895 | 0.001238 | 0.001302 | 0.001049 |
| as_tuple.test | RUN | 0.674420 | 3.469919 | 3.278243 | 0.001456 | 0.001352 | 0.001245 |
| as_tuple_select.test | RUN | 0.688262 | 3.452589 | 3.274062 | 0.001507 | 0.001295 | 0.001195 |
| associated_allocator.test | LINK | 0.134528 | 0.275679 | 0.352118 | — | — | — |
| associated_allocator_select.test | LINK | 0.133301 | 0.273662 | 0.353470 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.145944 | 0.305363 | 0.374673 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.143136 | 0.294985 | 0.396525 | — | — | — |
| associated_executor.test | LINK | 0.211442 | 0.531541 | 0.615389 | — | — | — |
| associated_executor_select.test | LINK | 0.209809 | 0.527853 | 0.624720 | — | — | — |
| associated_immediate_executor.test | LINK | 0.195657 | 0.494036 | 0.589920 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.200839 | 0.493491 | 0.551940 | — | — | — |
| associator.test | LINK | 0.107985 | 0.236351 | 0.288889 | — | — | — |
| associator_select.test | LINK | 0.111794 | 0.237186 | 0.294286 | — | — | — |
| awaitable.test | LINK | 0.106731 | 0.234440 | 0.288694 | — | — | — |
| awaitable_select.test | LINK | 0.108717 | 0.237906 | 0.285896 | — | — | — |
| basic_datagram_socket.test | LINK | 0.341123 | 0.750532 | 1.067860 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.344743 | 0.760911 | 1.099774 | — | — | — |
| basic_deadline_timer.test | LINK | 0.406069 | 0.889576 | 1.225752 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.396784 | 0.901694 | 1.247440 | — | — | — |
| basic_file.test | LINK | 0.109010 | 0.233460 | 0.283874 | — | — | — |
| basic_file_select.test | LINK | 0.108577 | 0.234373 | 0.275751 | — | — | — |
| basic_random_access_file.test | LINK | 0.110706 | 0.231921 | 0.289797 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.112866 | 0.230680 | 0.277608 | — | — | — |
| basic_raw_socket.test | LINK | 0.342429 | 0.752829 | 1.080183 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.349881 | 0.758447 | 1.092862 | — | — | — |
| basic_readable_pipe.test | LINK | 0.332789 | 0.713803 | 0.930234 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.342922 | 0.759941 | 1.120619 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.334195 | 0.747980 | 1.073401 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.341278 | 0.760202 | 1.101235 | — | — | — |
| basic_signal_set.test | LINK | 0.313203 | 0.691071 | 0.839233 | — | — | — |
| basic_signal_set_select.test | LINK | 0.327878 | 0.738696 | 1.044561 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.334721 | 0.752807 | 1.079111 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.353222 | 0.777086 | 1.103786 | — | — | — |
| basic_stream_file.test | LINK | 0.108295 | 0.241232 | 0.277655 | — | — | — |
| basic_stream_file_select.test | LINK | 0.110904 | 0.244498 | 0.279113 | — | — | — |
| basic_stream_socket.test | LINK | 0.337153 | 0.768210 | 1.077073 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.347186 | 0.777502 | 1.097663 | — | — | — |
| basic_streambuf.test | LINK | 0.162444 | 0.342685 | 0.421524 | — | — | — |
| basic_streambuf_select.test | LINK | 0.167300 | 0.342630 | 0.417312 | — | — | — |
| basic_waitable_timer.test | LINK | 0.319408 | 0.707116 | 1.007762 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.324143 | 0.728655 | 1.023183 | — | — | — |
| basic_writable_pipe.test | LINK | 0.324436 | 0.722797 | 0.935989 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.339094 | 0.760451 | 1.133326 | — | — | — |
| bind_allocator.test | RUN | 0.563211 | 2.914042 | 2.537176 | 0.001738 | 0.001872 | 0.001732 |
| bind_allocator_select.test | RUN | 0.578264 | 2.982735 | 2.498367 | 0.001347 | 0.001593 | 0.001481 |
| bind_cancellation_slot.test | RUN | 0.578101 | 2.982449 | 2.603199 | 0.001014 | 0.000912 | 0.000850 |
| bind_cancellation_slot_select.test | RUN | 0.579204 | 2.970337 | 2.480946 | 0.000968 | 0.000932 | 0.000818 |
| bind_executor.test | RUN | 0.390836 | 2.035016 | 1.621296 | 0.001658 | 0.001548 | 0.001500 |
| bind_executor_select.test | RUN | 0.398134 | 2.065135 | 1.592151 | 0.001449 | 0.001455 | 0.001308 |
| bind_immediate_executor.test | RUN | 0.290826 | 1.672071 | 1.029261 | 0.000977 | 0.000901 | 0.000862 |
| bind_immediate_executor_select.test | RUN | 0.301262 | 1.632516 | 1.129222 | 0.000947 | 0.000940 | 0.000814 |
| buffer.test | RUN | 0.175281 | 0.685678 | 0.609826 | 0.000931 | 0.000931 | 0.000837 |
| buffer_select.test | RUN | 0.172433 | 0.685613 | 0.601666 | 0.000912 | 0.000855 | 0.000808 |
| buffer_registration.test | LINK | 0.135629 | 0.340536 | 0.348848 | — | — | — |
| buffer_registration_select.test | LINK | 0.138392 | 0.336039 | 0.351071 | — | — | — |
| buffered_read_stream.test | RUN | 0.655806 | 4.558627 | 3.631108 | 0.001278 | 0.001419 | 0.001558 |
| buffered_read_stream_select.test | RUN | 0.662979 | 4.492906 | 3.592188 | 0.001222 | 0.001650 | 0.001354 |
| buffered_stream.test | RUN | 0.887564 | 7.142487 | 6.533567 | 0.001864 | 0.001586 | 0.001506 |
| buffered_stream_select.test | RUN | 0.945002 | 7.184537 | 6.343853 | 0.001657 | 0.001514 | 0.001471 |
| buffered_write_stream.test | RUN | 1.117696 | 6.176902 | 5.579984 | 0.001740 | 0.001550 | 0.001350 |
| buffered_write_stream_select.test | RUN | 1.116853 | 6.277809 | 5.374575 | 0.001581 | 0.001476 | 0.001447 |
| buffers_iterator.test | RUN | 0.311734 | 0.551265 | 0.870046 | 0.001194 | 0.001120 | 0.001094 |
| buffers_iterator_select.test | RUN | 0.316453 | 0.533103 | 0.865647 | 0.001245 | 0.001228 | 0.001002 |
| cancel_after.test | RUN | 0.908285 | 4.784288 | 3.976998 | 0.003832 | 0.002670 | 0.002515 |
| cancel_after_select.test | RUN | 0.933283 | 4.790014 | 3.938199 | 0.003650 | 0.002549 | 0.002412 |
| cancel_at.test | RUN | 0.810073 | 4.259193 | 3.964533 | 0.003445 | 0.002364 | 0.002117 |
| cancel_at_select.test | RUN | 0.791049 | 4.241868 | 3.922405 | 0.002853 | 0.002336 | 0.002069 |
| cancellation_signal.test | LINK | 0.096654 | 0.199726 | 0.341897 | — | — | — |
| cancellation_signal_select.test | LINK | 0.095735 | 0.195982 | 0.365171 | — | — | — |
| cancellation_state.test | LINK | 0.095357 | 0.193165 | 0.349833 | — | — | — |
| cancellation_state_select.test | LINK | 0.141279 | 0.197363 | 0.369539 | — | — | — |
| cancellation_type.test | LINK | 0.107058 | 0.153369 | 0.286963 | — | — | — |
| cancellation_type_select.test | LINK | 0.106457 | 0.154156 | 0.290318 | — | — | — |
| co_composed.test | RUN | 0.108856 | 0.153491 | 0.290600 | 0.001229 | 0.000906 | 0.001058 |
| co_composed_select.test | RUN | 0.109154 | 0.153476 | 0.276517 | 0.001133 | 0.001142 | 0.000923 |
| co_spawn.test | LINK | 0.108041 | 0.184831 | 0.285102 | — | — | — |
| co_spawn_select.test | LINK | 0.109574 | 0.230215 | 0.280616 | — | — | — |
| completion_condition.test | LINK | 0.147483 | 0.363372 | 0.374262 | — | — | — |
| completion_condition_select.test | LINK | 0.142035 | 0.365957 | 0.386577 | — | — | — |
| compose.test | RUN | 0.702471 | 3.669628 | 3.250193 | 0.001770 | 0.001715 | 0.001486 |
| compose_select.test | RUN | 0.710074 | 3.638103 | 3.184802 | 0.001996 | 0.001241 | 0.001353 |
| composed.test | RUN | 0.695153 | 3.620250 | 3.202186 | 0.001544 | 0.001264 | 0.001168 |
| composed_select.test | RUN | 0.660506 | 3.582358 | 3.178148 | 0.001536 | 0.001207 | 0.001107 |
| config.test | RUN | 0.355027 | 2.348567 | 1.481664 | 0.001550 | 0.001302 | 0.001190 |
| config_select.test | RUN | 0.380341 | 2.477088 | 1.660735 | 0.001436 | 0.001399 | 0.001077 |
| connect.test | LINK | 1.108841 | 7.846849 | 6.722292 | — | — | — |
| connect_select.test | LINK | 1.122350 | 7.790298 | 6.787816 | — | — | — |
| connect_pipe.test | RUN | 0.594171 | 2.945904 | 2.509417 | 0.001450 | 0.001427 | 0.001206 |
| connect_pipe_select.test | RUN | 0.613924 | 3.032324 | 2.687837 | 0.001316 | 0.001304 | 0.001111 |
| consign.test | RUN | 0.521248 | 2.885831 | 2.301040 | 0.001360 | 0.001350 | 0.001126 |
| consign_select.test | RUN | 0.528186 | 2.914681 | 2.287070 | 0.001269 | 0.001435 | 0.001088 |
| coroutine.test | LINK | 0.112901 | 0.278366 | 0.307810 | — | — | — |
| coroutine_select.test | LINK | 0.114423 | 0.274928 | 0.321759 | — | — | — |
| deadline_timer.test | RUN | 0.760964 | 3.794160 | 3.327213 | 0.002703 | 0.002855 | 0.002405 |
| deadline_timer_select.test | RUN | 0.769260 | 3.765861 | 3.301694 | 0.002595 | 0.002417 | 0.002325 |
| deferred.test | RUN | 0.122103 | 0.253810 | 0.300099 | 0.001178 | 0.001204 | 0.001028 |
| deferred_select.test | RUN | 0.124050 | 0.263310 | 0.301454 | 0.001225 | 0.001190 | 0.001020 |
| detached.test | LINK | 0.140303 | 0.287402 | 0.336358 | — | — | — |
| detached_select.test | LINK | 0.136038 | 0.287109 | 0.337551 | — | — | — |
| disposition.test | RUN | 0.129760 | 0.698687 | 0.641470 | 0.001009 | 0.001194 | 0.001237 |
| disposition_select.test | RUN | 0.129043 | 0.686242 | 0.640661 | 0.001026 | 0.001299 | 0.001141 |
| error.test | RUN | 0.122966 | 0.664487 | 0.565750 | 0.001038 | 0.001269 | 0.001105 |
| error_select.test | RUN | 0.118274 | 0.660740 | 0.564819 | 0.000912 | 0.001279 | 0.001150 |
| file_base.test | LINK | 0.147265 | 0.545303 | 0.614512 | — | — | — |
| file_base_select.test | LINK | 0.156309 | 0.542887 | 0.593171 | — | — | — |
| fwd_first.test | LINK | 0.343314 | 0.935468 | 1.111497 | — | — | — |
| fwd_last.test | LINK | 0.346036 | 0.811517 | 1.100360 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.126591 | 0.315009 | 0.401775 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.126716 | 0.313986 | 0.397717 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.560191 | 2.948842 | 2.346361 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.555744 | 3.025495 | 2.298864 | — | — | — |
| generic_raw_protocol.test | LINK | 0.566041 | 2.961445 | 2.358779 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.555582 | 3.044061 | 2.312530 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.478896 | 2.495870 | 2.006952 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.481050 | 2.497121 | 1.976786 | — | — | — |
| generic_stream_protocol.test | LINK | 0.511106 | 2.687576 | 2.145885 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.510704 | 2.742057 | 2.143163 | — | — | — |
| high_resolution_timer.test | LINK | 0.216966 | 0.469907 | 0.613712 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.219565 | 0.487200 | 0.630003 | — | — | — |
| immediate.test | LINK | 0.147675 | 0.364368 | 0.383331 | — | — | — |
| immediate_select.test | LINK | 0.147950 | 0.363503 | 0.380487 | — | — | — |
| inline_executor.test | RUN | 0.182852 | 0.568291 | 0.573953 | 0.000883 | 0.000928 | 0.000828 |
| inline_executor_select.test | RUN | 0.182240 | 0.565850 | 0.571726 | 0.000978 | 0.000941 | 0.000823 |
| inline_or_executor.test | RUN | 0.300054 | 1.733480 | 1.168462 | 0.000898 | 0.000922 | 0.000875 |
| inline_or_executor_select.test | RUN | 0.308956 | 1.767241 | 1.255469 | 0.000932 | 0.000958 | 0.000798 |
| io_context.test | RUN | 0.435534 | 2.657582 | 2.027047 | 0.001758 | 0.001890 | 0.001750 |
| io_context_select.test | RUN | 0.439985 | 2.588578 | 2.007023 | 0.001597 | 0.001753 | 0.001512 |
| io_context_strand.test | RUN | 0.419160 | 2.238096 | 1.764375 | 0.001848 | 0.001613 | 0.001592 |
| io_context_strand_select.test | RUN | 0.422323 | 2.211723 | 1.756881 | 0.001541 | 0.001569 | 0.001577 |
| ip_address.test | LINK | 0.152983 | 0.516835 | 0.703923 | — | — | — |
| ip_address_select.test | LINK | 0.151892 | 0.511675 | 0.735253 | — | — | — |
| ip_address_v4.test | LINK | 0.154555 | 0.539186 | 0.885428 | — | — | — |
| ip_address_v4_select.test | LINK | 0.154279 | 0.538972 | 0.872411 | — | — | — |
| ip_address_v6.test | LINK | 0.175846 | 0.710091 | 1.087076 | — | — | — |
| ip_address_v6_select.test | LINK | 0.176306 | 0.711677 | 1.082368 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.133477 | 0.338074 | 0.689712 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.133212 | 0.336421 | 0.683821 | — | — | — |
| ip_basic_resolver.test | LINK | 0.220838 | 0.585922 | 1.023812 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.225780 | 0.688193 | 1.042220 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.073840 | 0.247883 | 0.286002 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.073466 | 0.235923 | 0.282812 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.133441 | 0.495620 | 0.663606 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.133262 | 0.494717 | 0.665029 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.127306 | 0.477056 | 0.647216 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.127236 | 0.472081 | 0.638940 | — | — | — |
| ip_host_name.test | RUN | 0.136575 | 0.656554 | 0.730892 | 0.000871 | 0.001350 | 0.001191 |
| ip_host_name_select.test | RUN | 0.136203 | 0.646282 | 0.732822 | 0.000937 | 0.001398 | 0.001093 |
| ip_icmp.test | RUN | 0.691822 | 6.232382 | 4.797085 | 0.001005 | 0.001177 | 0.001130 |
| ip_icmp_select.test | RUN | 0.693124 | 6.305603 | 4.705522 | 0.000988 | 0.001253 | 0.001193 |
| ip_multicast.test | RUN | 0.385161 | 3.163424 | 2.740807 | 0.001035 | 0.001435 | 0.001295 |
| ip_multicast_select.test | RUN | 0.396013 | 3.115280 | 2.704188 | 0.001009 | 0.001508 | 0.001140 |
| ip_resolver_query_base.test | LINK | 0.083158 | 0.258917 | 0.308074 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.083679 | 0.259577 | 0.307635 | — | — | — |
| ip_tcp.test | RUN | 1.030540 | 9.276775 | 7.538141 | 0.001339 | 0.001833 | 0.001609 |
| ip_tcp_select.test | RUN | 1.029405 | 9.665463 | 7.368670 | 0.001298 | 0.001876 | 0.001401 |
| ip_udp.test | RUN | 0.738633 | 6.534336 | 5.137417 | 0.001140 | 0.001451 | 0.001247 |
| ip_udp_select.test | RUN | 0.736151 | 6.712669 | 4.988440 | 0.001136 | 0.001604 | 0.001456 |
| ip_unicast.test | RUN | 0.362901 | 2.841146 | 2.371797 | 0.001011 | 0.001508 | 0.001170 |
| ip_unicast_select.test | RUN | 0.367514 | 2.896977 | 2.345346 | 0.000945 | 0.001291 | 0.001076 |
| ip_v6_only.test | RUN | 0.368825 | 2.947451 | 2.442862 | 0.001029 | 0.001485 | 0.001190 |
| ip_v6_only_select.test | RUN | 0.377900 | 3.065427 | 2.408285 | 0.000940 | 0.001278 | 0.001190 |
| is_read_buffered.test | RUN | 0.253769 | 0.872457 | 1.243021 | 0.000953 | 0.001320 | 0.001101 |
| is_read_buffered_select.test | RUN | 0.259380 | 0.876592 | 1.266297 | 0.000906 | 0.001340 | 0.001016 |
| is_write_buffered.test | RUN | 0.251739 | 0.874777 | 1.253105 | 0.000890 | 0.001257 | 0.001066 |
| is_write_buffered_select.test | RUN | 0.257480 | 0.895568 | 1.270081 | 0.000902 | 0.001446 | 0.001112 |
| local_basic_endpoint.test | LINK | 0.126880 | 0.487414 | 0.642419 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.126543 | 0.482687 | 0.647249 | — | — | — |
| local_connect_pair.test | LINK | 0.343665 | 2.896874 | 2.248408 | — | — | — |
| local_connect_pair_select.test | LINK | 0.347816 | 2.875946 | 2.212233 | — | — | — |
| local_datagram_protocol.test | LINK | 0.465361 | 3.773037 | 3.194292 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.476544 | 3.863414 | 3.145816 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.478729 | 3.745393 | 3.192645 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.478609 | 3.810215 | 3.192645 | — | — | — |
| local_stream_protocol.test | LINK | 0.445296 | 3.582748 | 3.051777 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.453957 | 3.593101 | 3.029548 | — | — | — |
| placeholders.test | LINK | 0.078552 | 0.259691 | 0.318498 | — | — | — |
| placeholders_select.test | LINK | 0.080045 | 0.265382 | 0.309450 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.222922 | 0.734892 | 0.932297 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.229659 | 0.776529 | 1.133312 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.224085 | 0.742190 | 0.950629 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.230471 | 0.777837 | 1.146882 | — | — | — |
| posix_descriptor_base.test | LINK | 0.088543 | 0.272703 | 0.305776 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.088300 | 0.270613 | 0.301890 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.459620 | 3.646951 | 2.983731 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.471258 | 3.687716 | 3.044865 | — | — | — |
| prepend.test | RUN | 0.505526 | 2.919203 | 2.335521 | 0.001398 | 0.001304 | 0.001208 |
| prepend_select.test | RUN | 0.519872 | 2.982725 | 2.324099 | 0.001250 | 0.001207 | 0.001095 |
| random_access_file.test | LINK | 0.298415 | 0.651478 | 0.762479 | — | — | — |
| random_access_file_select.test | LINK | 0.312416 | 0.693966 | 0.951807 | — | — | — |
| read.test | RUN | 1.672946 | 18.334959 | 13.400457 | 0.001959 | 0.001730 | 0.001684 |
| read_select.test | RUN | 1.694575 | 18.392768 | 13.667336 | 0.001688 | 0.001826 | 0.001611 |
| read_at.test | RUN | 1.672370 | 23.944593 | 18.013682 | 0.002077 | 0.002304 | 0.002053 |
| read_at_select.test | RUN | 1.681533 | 24.158283 | 18.225693 | 0.001978 | 0.002359 | 0.001942 |
| read_until.test | RUN | 0.868104 | 7.211189 | 5.024232 | 0.001427 | 0.001541 | 0.001244 |
| read_until_select.test | RUN | 0.878249 | 7.233913 | 5.222129 | 0.001564 | 0.001586 | 0.001441 |
| readable_pipe.test | LINK | 0.540812 | 2.991213 | 2.338216 | — | — | — |
| readable_pipe_select.test | LINK | 0.556836 | 3.111426 | 2.485050 | — | — | — |
| recycling_allocator.test | RUN | 0.160527 | 0.421435 | 0.460665 | 0.000966 | 0.001304 | 0.001134 |
| recycling_allocator_select.test | RUN | 0.162134 | 0.414928 | 0.462060 | 0.001269 | 0.001225 | 0.001103 |
| redirect_disposition.test | LINK | 0.704029 | 4.163961 | 3.500693 | — | — | — |
| redirect_disposition_select.test | LINK | 0.715735 | 4.073308 | 3.510793 | — | — | — |
| redirect_error.test | LINK | 0.633814 | 3.429953 | 3.036546 | — | — | — |
| redirect_error_select.test | LINK | 0.634814 | 3.402174 | 3.036461 | — | — | — |
| registered_buffer.test | LINK | 0.155301 | 0.334676 | 0.406542 | — | — | — |
| registered_buffer_select.test | LINK | 0.156343 | 0.336717 | 0.406425 | — | — | — |
| signal_set.test | RUN | 0.515518 | 2.906031 | 2.203909 | 0.001203 | 0.001194 | 0.001198 |
| signal_set_select.test | RUN | 0.538321 | 2.994304 | 2.429459 | 0.001368 | 0.001388 | 0.001155 |
| signal_set_base.test | LINK | 0.125719 | 0.264792 | 0.287261 | — | — | — |
| signal_set_base_select.test | LINK | 0.126128 | 0.263667 | 0.294196 | — | — | — |
| socket_base.test | RUN | 0.640128 | 4.245617 | 3.291949 | 0.001577 | 0.001500 | 0.001282 |
| socket_base_select.test | RUN | 0.640600 | 4.108344 | 3.271924 | 0.001434 | 0.001388 | 0.001208 |
| spawn.test | RUN | 1.101742 | 6.993239 | 5.701401 | 0.001569 | 0.001450 | 0.001289 |
| spawn_select.test | RUN | 1.116796 | 6.918148 | 5.725663 | 0.001630 | 0.001544 | 0.001396 |
| static_thread_pool.test | RUN | 0.284362 | 0.650021 | 0.735501 | 0.001162 | 0.001176 | 0.001173 |
| static_thread_pool_select.test | RUN | 0.293838 | 0.683729 | 0.940630 | 0.001264 | 0.001288 | 0.001084 |
| steady_timer.test | LINK | 0.326109 | 0.716673 | 1.002180 | — | — | — |
| steady_timer_select.test | LINK | 0.322159 | 0.738763 | 1.032140 | — | — | — |
| strand.test | RUN | 0.689203 | 3.874430 | 3.383827 | 0.001914 | 0.002126 | 0.001700 |
| strand_select.test | RUN | 0.696352 | 3.875163 | 3.391344 | 0.001940 | 0.001918 | 0.001968 |
| stream_file.test | LINK | 0.304021 | 0.601529 | 0.758998 | — | — | — |
| stream_file_select.test | LINK | 0.305947 | 0.603198 | 0.965776 | — | — | — |
| streambuf.test | RUN | 0.176697 | 0.367193 | 0.540948 | 0.000929 | 0.000931 | 0.001090 |
| streambuf_select.test | RUN | 0.140761 | 0.364512 | 0.492539 | 0.000912 | 0.000910 | 0.000820 |
| system_timer.test | LINK | 0.443557 | 2.491686 | 2.027075 | — | — | — |
| system_timer_select.test | LINK | 0.452294 | 2.458912 | 1.958791 | — | — | — |
| system_context.test | LINK | 0.194081 | 0.422059 | 0.457106 | — | — | — |
| system_context_select.test | LINK | 0.203722 | 0.451893 | 0.573833 | — | — | — |
| system_executor.test | LINK | 0.261058 | 1.417655 | 0.937154 | — | — | — |
| system_executor_select.test | LINK | 0.272813 | 1.387496 | 1.028680 | — | — | — |
| this_coro.test | LINK | 0.073023 | 0.158674 | 0.180086 | — | — | — |
| this_coro_select.test | LINK | 0.072078 | 0.157477 | 0.177723 | — | — | — |
| thread_pool.test | RUN | 0.313350 | 1.817310 | 1.216204 | 0.001609 | 0.001530 | 0.001510 |
| thread_pool_select.test | RUN | 0.320423 | 1.841720 | 1.305908 | 0.001551 | 0.001434 | 0.001497 |
| time_traits.test | LINK | 0.162780 | 0.326930 | 0.374571 | — | — | — |
| time_traits_select.test | LINK | 0.163873 | 0.359961 | 0.363721 | — | — | — |
| ts_buffer.test | LINK | 0.156382 | 0.547916 | 0.390561 | — | — | — |
| ts_buffer_select.test | LINK | 0.157514 | 0.556676 | 0.387611 | — | — | — |
| ts_executor.test | LINK | 0.224971 | 0.771597 | 0.654176 | — | — | — |
| ts_executor_select.test | LINK | 0.235815 | 0.812270 | 0.726689 | — | — | — |
| ts_internet.test | LINK | 0.252336 | 0.841303 | 0.893339 | — | — | — |
| ts_internet_select.test | LINK | 0.252641 | 0.870792 | 0.882881 | — | — | — |
| ts_io_context.test | LINK | 0.200193 | 0.648416 | 0.762877 | — | — | — |
| ts_io_context_select.test | LINK | 0.208298 | 0.685491 | 0.964480 | — | — | — |
| ts_net.test | LINK | 0.296978 | 1.013395 | 1.527315 | — | — | — |
| ts_net_select.test | LINK | 0.305254 | 1.038911 | 1.562445 | — | — | — |
| ts_netfwd.test | LINK | 0.298222 | 1.012544 | 1.500842 | — | — | — |
| ts_netfwd_select.test | LINK | 0.299520 | 1.041696 | 1.538656 | — | — | — |
| ts_socket.test | LINK | 0.242361 | 0.796930 | 1.153418 | — | — | — |
| ts_socket_select.test | LINK | 0.245992 | 0.819219 | 1.177441 | — | — | — |
| ts_timer.test | LINK | 0.213742 | 0.708814 | 1.005559 | — | — | — |
| ts_timer_select.test | LINK | 0.219059 | 0.731386 | 1.021215 | — | — | — |
| use_awaitable.test | LINK | 0.070932 | 0.235542 | 0.290013 | — | — | — |
| use_awaitable_select.test | LINK | 0.071772 | 0.236156 | 0.277043 | — | — | — |
| wait_traits.test | LINK | 0.072875 | 0.239545 | 0.283868 | — | — | — |
| wait_traits_select.test | LINK | 0.071656 | 0.235932 | 0.279647 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.071959 | 0.238573 | 0.283634 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.072007 | 0.234243 | 0.280121 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.072616 | 0.238876 | 0.277372 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.070566 | 0.234521 | 0.285530 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.072647 | 0.235267 | 0.282962 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.070421 | 0.238011 | 0.284464 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.072045 | 0.238073 | 0.282188 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.071590 | 0.231532 | 0.276696 | — | — | — |
| windows_object_handle.test | LINK | 0.200939 | 0.649831 | 0.755743 | — | — | — |
| windows_object_handle_select.test | LINK | 0.211049 | 0.695285 | 0.949824 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.208119 | 0.693173 | 0.826248 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.218795 | 0.727307 | 1.032961 | — | — | — |
| windows_random_access_handle.test | LINK | 0.201807 | 0.649514 | 0.760329 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.211061 | 0.691109 | 0.955931 | — | — | — |
| windows_stream_handle.test | LINK | 0.202925 | 0.654915 | 0.754025 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.212728 | 0.696220 | 0.955244 | — | — | — |
| writable_pipe.test | LINK | 0.376430 | 2.930937 | 2.453287 | — | — | — |
| writable_pipe_select.test | LINK | 0.425463 | 3.017019 | 2.561047 | — | — | — |
| write.test | RUN | 1.679419 | 15.057456 | 13.329425 | 0.001946 | 0.001838 | 0.001732 |
| write_select.test | RUN | 1.704803 | 15.161351 | 13.444303 | 0.001736 | 0.001900 | 0.001626 |
| write_at.test | RUN | 1.727792 | 20.079229 | 16.846192 | 0.002195 | 0.001842 | 0.001731 |
| write_at_select.test | RUN | 1.744637 | 20.021395 | 16.897043 | 0.001946 | 0.001856 | 0.001755 |
| any_executor.test | RUN | 0.685785 | 6.620097 | 5.662198 | 0.001782 | 0.001743 | 0.001692 |
| blocking.test | RUN | 1.529152 | 8.852873 | 11.306533 | 0.003488 | 0.003246 | 0.003115 |
| blocking_adaptation.test | RUN | 0.760701 | 3.719090 | 5.018293 | 0.002290 | 0.001962 | 0.002050 |
| context_as.test | RUN | 0.443380 | 2.583492 | 1.705620 | 0.001365 | 0.001391 | 0.001239 |
| executor.test | RUN | 0.113899 | 0.246360 | 0.297248 | 0.001184 | 0.001203 | 0.001146 |
| inline_exception_handling.test | RUN | 1.497078 | 8.189645 | 10.806606 | 0.003202 | 0.002259 | 0.002317 |
| invocable_archetype.test | RUN | 0.114244 | 0.241984 | 0.303226 | 0.001335 | 0.001325 | 0.001127 |
| mapping.test | RUN | 1.431313 | 8.291487 | 11.273255 | 0.002427 | 0.002352 | 0.002310 |
| outstanding_work.test | RUN | 0.702838 | 3.649119 | 4.966671 | 0.002164 | 0.002012 | 0.002044 |
| prefer_only.test | RUN | 0.223745 | 1.425254 | 1.070174 | 0.001335 | 0.001373 | 0.001133 |
| relationship.test | RUN | 0.556929 | 3.145732 | 4.708176 | 0.001541 | 0.001678 | 0.001399 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.999×, 0.985× | 1.002× |
| clang | 0.991× | 0.986×, 0.997× | 0.988× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 2 | 0.001207s | 0.001269s | 0.001260s | byte equality observed |
| any_completion_executor_select.test | 7 | 0.001181s | 0.001186s | 0.001213s | byte equality observed |
| any_completion_handler.test | 10 | 0.000999s | 0.000997s | 0.000993s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001001s | 0.000996s | 0.000993s | byte equality observed |
| any_io_executor.test | 3 | 0.001126s | 0.001189s | 0.001203s | byte equality observed |
| any_io_executor_select.test | 7 | 0.001198s | 0.001184s | 0.001201s | byte equality observed |
| append.test | 7 | 0.000953s | 0.000954s | 0.000944s | byte equality observed |
| append_select.test | 10 | 0.000942s | 0.000925s | 0.000938s | byte equality observed |
| as_tuple.test | 8 | 0.001021s | 0.000999s | 0.001019s | byte equality observed |
| as_tuple_select.test | 9 | 0.000939s | 0.000947s | 0.000931s | byte equality observed |
| bind_allocator.test | 1 | 0.001390s | 0.001354s | 0.001409s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001115s | 0.001116s | 0.001139s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000831s | 0.000827s | 0.000838s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000785s | 0.000770s | 0.000782s | byte equality observed |
| bind_executor.test | 1 | 0.001357s | 0.001328s | 0.001410s | byte equality observed |
| bind_executor_select.test | 1 | 0.001646s | 0.001319s | 0.001601s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000879s | 0.000867s | 0.000883s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000874s | 0.000842s | 0.000825s | byte equality observed |
| buffer.test | 10 | 0.000835s | 0.000823s | 0.000815s | byte equality observed |
| buffer_select.test | 10 | 0.000818s | 0.000796s | 0.000803s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001002s | 0.001016s | 0.001017s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.000984s | 0.000982s | 0.000984s | byte equality observed |
| buffered_stream.test | 10 | 0.000991s | 0.000996s | 0.000987s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000967s | 0.000984s | 0.000958s | byte equality observed |
| buffered_write_stream.test | 10 | 0.000996s | 0.000981s | 0.000975s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000989s | 0.000973s | 0.000989s | byte equality observed |
| buffers_iterator.test | 10 | 0.000807s | 0.000799s | 0.000795s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000750s | 0.000737s | 0.000747s | byte equality observed |
| cancel_after.test | 1 | 0.002684s | 0.002393s | 0.002851s | byte equality observed |
| cancel_after_select.test | 1 | 0.002273s | 0.002102s | 0.002516s | byte equality observed |
| cancel_at.test | 1 | 0.002729s | 0.002591s | 0.002932s | byte equality observed |
| cancel_at_select.test | 1 | 0.002672s | 0.002483s | 0.002904s | byte equality observed |
| co_composed.test | 10 | 0.000811s | 0.000820s | 0.000829s | byte equality observed |
| co_composed_select.test | 10 | 0.000755s | 0.000759s | 0.000798s | byte equality observed |
| compose.test | 1 | 0.001405s | 0.001338s | 0.001403s | byte equality observed |
| compose_select.test | 1 | 0.001124s | 0.001064s | 0.001143s | byte equality observed |
| composed.test | 1 | 0.001555s | 0.001381s | 0.001658s | byte equality observed |
| composed_select.test | 1 | 0.001269s | 0.001198s | 0.001365s | byte equality observed |
| config.test | 10 | 0.000884s | 0.000876s | 0.000866s | byte equality observed |
| config_select.test | 10 | 0.000849s | 0.000857s | 0.000836s | byte equality observed |
| connect_pipe.test | 10 | 0.000874s | 0.000860s | 0.000869s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000836s | 0.000882s | 0.000854s | byte equality observed |
| consign.test | 10 | 0.000846s | 0.000870s | 0.000886s | byte equality observed |
| consign_select.test | 10 | 0.000797s | 0.000791s | 0.000820s | byte equality observed |
| deadline_timer.test | 1 | 0.002112s | 0.002096s | 0.002201s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001851s | 0.001830s | 0.001863s | byte equality observed |
| deferred.test | 10 | 0.000799s | 0.000785s | 0.000816s | byte equality observed |
| deferred_select.test | 10 | 0.000716s | 0.000726s | 0.000732s | byte equality observed |
| disposition.test | 10 | 0.000771s | 0.000753s | 0.000777s | byte equality observed |
| disposition_select.test | 10 | 0.000770s | 0.000763s | 0.000765s | byte equality observed |
| error.test | 10 | 0.000763s | 0.000748s | 0.000754s | byte equality observed |
| error_select.test | 10 | 0.000753s | 0.000744s | 0.000757s | byte equality observed |
| inline_executor.test | 10 | 0.000754s | 0.000733s | 0.000748s | byte equality observed |
| inline_executor_select.test | 10 | 0.000756s | 0.000737s | 0.000752s | byte equality observed |
| inline_or_executor.test | 10 | 0.000771s | 0.000756s | 0.000760s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000757s | 0.000752s | 0.000752s | byte equality observed |
| io_context.test | 1 | 0.001699s | 0.001719s | 0.001712s | byte equality observed |
| io_context_select.test | 1 | 0.001918s | 0.001599s | 0.001953s | byte equality observed |
| io_context_strand.test | 1 | 0.002003s | 0.001929s | 0.001965s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001711s | 0.001524s | 0.001772s | byte equality observed |
| ip_host_name.test | 10 | 0.000829s | 0.000814s | 0.000826s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000747s | 0.000736s | 0.000745s | byte equality observed |
| ip_icmp.test | 10 | 0.000780s | 0.000760s | 0.000751s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000766s | 0.000753s | 0.000750s | byte equality observed |
| ip_multicast.test | 10 | 0.000837s | 0.000833s | 0.000823s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000815s | 0.000811s | 0.000810s | byte equality observed |
| ip_tcp.test | 10 | 0.001036s | 0.001030s | 0.001023s | byte equality observed |
| ip_tcp_select.test | 10 | 0.000990s | 0.000988s | 0.000982s | byte equality observed |
| ip_udp.test | 10 | 0.000845s | 0.000836s | 0.000826s | byte equality observed |
| ip_udp_select.test | 10 | 0.000836s | 0.000833s | 0.000817s | byte equality observed |
| ip_unicast.test | 10 | 0.000807s | 0.000800s | 0.000793s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000792s | 0.000785s | 0.000767s | byte equality observed |
| ip_v6_only.test | 10 | 0.000800s | 0.000803s | 0.000796s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000785s | 0.000791s | 0.000780s | byte equality observed |
| is_read_buffered.test | 10 | 0.000739s | 0.000730s | 0.000735s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000739s | 0.000731s | 0.000736s | byte equality observed |
| is_write_buffered.test | 10 | 0.000745s | 0.000736s | 0.000729s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000744s | 0.000727s | 0.000729s | byte equality observed |
| prepend.test | 10 | 0.000794s | 0.000796s | 0.000781s | byte equality observed |
| prepend_select.test | 10 | 0.000778s | 0.000819s | 0.000761s | byte equality observed |
| read.test | 10 | 0.001077s | 0.001114s | 0.001046s | byte equality observed |
| read_at.test | 10 | 0.001294s | 0.001443s | 0.001291s | byte equality observed |
| read_at_select.test | 10 | 0.001291s | 0.001420s | 0.001287s | byte equality observed |
| read_select.test | 10 | 0.001077s | 0.001124s | 0.001056s | byte equality observed |
| read_until.test | 10 | 0.000887s | 0.000932s | 0.000863s | byte equality observed |
| read_until_select.test | 10 | 0.000924s | 0.000928s | 0.000863s | byte equality observed |
| recycling_allocator.test | 10 | 0.000790s | 0.000795s | 0.000732s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000812s | 0.000784s | 0.000777s | byte equality observed |
| signal_set.test | 10 | 0.000806s | 0.000790s | 0.000809s | byte equality observed |
| signal_set_select.test | 10 | 0.000821s | 0.000810s | 0.000810s | byte equality observed |
| socket_base.test | 10 | 0.000862s | 0.000877s | 0.000872s | byte equality observed |
| socket_base_select.test | 10 | 0.000873s | 0.000849s | 0.000848s | byte equality observed |
| spawn.test | 10 | 0.000965s | 0.000940s | 0.000946s | byte equality observed |
| spawn_select.test | 10 | 0.000956s | 0.000936s | 0.000941s | byte equality observed |
| static_thread_pool.test | 10 | 0.000817s | 0.000800s | 0.000763s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000768s | 0.000753s | 0.000772s | byte equality observed |
| strand.test | 1 | 0.001622s | 0.001534s | 0.001669s | byte equality observed |
| strand_select.test | 1 | 0.001421s | 0.001393s | 0.001439s | byte equality observed |
| streambuf.test | 10 | 0.000848s | 0.000860s | 0.000828s | byte equality observed |
| streambuf_select.test | 10 | 0.000818s | 0.000848s | 0.000821s | byte equality observed |
| thread_pool.test | 10 | 0.001524s | 0.001502s | 0.001461s | byte equality observed |
| thread_pool_select.test | 10 | 0.001507s | 0.001519s | 0.001524s | byte equality observed |
| write.test | 10 | 0.001192s | 0.001149s | 0.001159s | byte equality observed |
| write_at.test | 10 | 0.001297s | 0.001275s | 0.001313s | byte equality observed |
| write_at_select.test | 10 | 0.001282s | 0.001271s | 0.001269s | byte equality observed |
| write_select.test | 10 | 0.001174s | 0.001145s | 0.001156s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
