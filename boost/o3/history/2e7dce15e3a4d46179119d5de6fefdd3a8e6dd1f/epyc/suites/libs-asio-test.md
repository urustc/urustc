# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.888877 | 4.748143 | 4.554544 | 0.003150 | 0.003118 | 0.003103 |
| any_completion_executor_select.test | RUN | 0.931272 | 4.774220 | 4.773012 | 0.003160 | 0.002891 | 0.003001 |
| any_completion_handler.test | RUN | 0.909888 | 4.318999 | 4.143367 | 0.002489 | 0.002450 | 0.002382 |
| any_completion_handler_select.test | RUN | 0.965077 | 4.449713 | 4.396760 | 0.001994 | 0.002512 | 0.002474 |
| any_io_executor.test | RUN | 0.950727 | 5.120726 | 4.954505 | 0.002412 | 0.002856 | 0.002704 |
| any_io_executor_select.test | RUN | 0.971710 | 5.067262 | 5.161856 | 0.002924 | 0.003124 | 0.002820 |
| append.test | RUN | 0.766027 | 4.056115 | 3.642582 | 0.002176 | 0.002275 | 0.002236 |
| append_select.test | RUN | 0.784870 | 4.157525 | 3.675029 | 0.001954 | 0.002398 | 0.002094 |
| as_tuple.test | RUN | 1.018136 | 4.882517 | 5.202889 | 0.002385 | 0.002360 | 0.002120 |
| as_tuple_select.test | RUN | 1.023150 | 4.848150 | 5.140258 | 0.002074 | 0.001953 | 0.002286 |
| associated_allocator.test | LINK | 0.232445 | 0.454031 | 0.577830 | — | — | — |
| associated_allocator_select.test | LINK | 0.226084 | 0.445847 | 0.585815 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.242904 | 0.495877 | 0.631370 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.244609 | 0.478288 | 0.619238 | — | — | — |
| associated_executor.test | LINK | 0.352626 | 0.823522 | 1.021795 | — | — | — |
| associated_executor_select.test | LINK | 0.360266 | 0.808759 | 1.026899 | — | — | — |
| associated_immediate_executor.test | LINK | 0.319923 | 0.743175 | 0.925684 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.329079 | 0.772736 | 0.926022 | — | — | — |
| associator.test | LINK | 0.180745 | 0.364971 | 0.490695 | — | — | — |
| associator_select.test | LINK | 0.181009 | 0.366658 | 0.492539 | — | — | — |
| awaitable.test | LINK | 0.183421 | 0.359784 | 0.444193 | — | — | — |
| awaitable_select.test | LINK | 0.187458 | 0.363348 | 0.492449 | — | — | — |
| basic_datagram_socket.test | LINK | 0.537263 | 1.136945 | 1.878355 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.548942 | 1.208407 | 1.937998 | — | — | — |
| basic_deadline_timer.test | LINK | 0.637452 | 1.332411 | 2.217216 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.653625 | 1.378205 | 2.196941 | — | — | — |
| basic_file.test | LINK | 0.186268 | 0.355234 | 0.509901 | — | — | — |
| basic_file_select.test | LINK | 0.184971 | 0.354924 | 0.499664 | — | — | — |
| basic_random_access_file.test | LINK | 0.183440 | 0.357752 | 0.500441 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.185135 | 0.358618 | 0.502041 | — | — | — |
| basic_raw_socket.test | LINK | 0.539875 | 1.146990 | 1.916323 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.557885 | 1.188585 | 1.968274 | — | — | — |
| basic_readable_pipe.test | LINK | 0.519335 | 1.103288 | 1.655639 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.563274 | 1.171046 | 1.989993 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.550789 | 1.168169 | 1.897475 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.553349 | 1.171427 | 1.938766 | — | — | — |
| basic_signal_set.test | LINK | 0.504697 | 1.086694 | 1.412498 | — | — | — |
| basic_signal_set_select.test | LINK | 0.527201 | 1.137082 | 1.758566 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.543358 | 1.173752 | 1.817419 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.545841 | 1.218733 | 1.863134 | — | — | — |
| basic_stream_file.test | LINK | 0.185449 | 0.363629 | 0.511502 | — | — | — |
| basic_stream_file_select.test | LINK | 0.183022 | 0.363321 | 0.514106 | — | — | — |
| basic_stream_socket.test | LINK | 0.539766 | 1.137817 | 1.846764 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.557186 | 1.172012 | 1.878693 | — | — | — |
| basic_streambuf.test | LINK | 0.271859 | 0.539298 | 0.750009 | — | — | — |
| basic_streambuf_select.test | LINK | 0.277962 | 0.526712 | 0.738542 | — | — | — |
| basic_waitable_timer.test | LINK | 0.510707 | 1.055207 | 1.722208 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.528668 | 1.091371 | 1.755836 | — | — | — |
| basic_writable_pipe.test | LINK | 0.524557 | 1.125134 | 1.620843 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.555270 | 1.158869 | 1.957697 | — | — | — |
| bind_allocator.test | RUN | 0.843139 | 4.107448 | 4.115983 | 0.002523 | 0.002626 | 0.002281 |
| bind_allocator_select.test | RUN | 0.861251 | 4.183199 | 4.086969 | 0.002182 | 0.002194 | 0.002066 |
| bind_cancellation_slot.test | RUN | 0.851826 | 4.188564 | 4.204013 | 0.001831 | 0.001858 | 0.001734 |
| bind_cancellation_slot_select.test | RUN | 0.848343 | 4.196374 | 4.038518 | 0.001786 | 0.001704 | 0.001687 |
| bind_executor.test | RUN | 0.570220 | 2.996513 | 2.492707 | 0.002421 | 0.003045 | 0.002565 |
| bind_executor_select.test | RUN | 0.591567 | 3.084808 | 2.551215 | 0.002244 | 0.002847 | 0.002864 |
| bind_immediate_executor.test | RUN | 0.443257 | 2.623373 | 1.648361 | 0.001604 | 0.001692 | 0.001615 |
| bind_immediate_executor_select.test | RUN | 0.460706 | 2.487497 | 1.792463 | 0.001796 | 0.001664 | 0.001585 |
| buffer.test | RUN | 0.294715 | 1.000616 | 0.982102 | 0.001766 | 0.001434 | 0.001633 |
| buffer_select.test | RUN | 0.300198 | 1.000442 | 0.972225 | 0.001684 | 0.001633 | 0.001554 |
| buffer_registration.test | LINK | 0.227779 | 0.515312 | 0.593735 | — | — | — |
| buffer_registration_select.test | LINK | 0.230877 | 0.518030 | 0.586862 | — | — | — |
| buffered_read_stream.test | RUN | 0.957244 | 6.475453 | 6.470127 | 0.002160 | 0.002799 | 0.002525 |
| buffered_read_stream_select.test | RUN | 0.974127 | 6.623863 | 6.229568 | 0.002112 | 0.002721 | 0.002792 |
| buffered_stream.test | RUN | 1.802166 | 9.668112 | 9.986617 | 0.002616 | 0.002865 | 0.002837 |
| buffered_stream_select.test | RUN | 1.873976 | 9.749657 | 9.709915 | 0.002483 | 0.002580 | 0.002929 |
| buffered_write_stream.test | RUN | 1.671791 | 8.456149 | 8.698519 | 0.002532 | 0.002190 | 0.002916 |
| buffered_write_stream_select.test | RUN | 1.692350 | 8.529799 | 8.284669 | 0.002738 | 0.002415 | 0.002851 |
| buffers_iterator.test | RUN | 0.443414 | 0.806073 | 1.450876 | 0.002542 | 0.002146 | 0.002130 |
| buffers_iterator_select.test | RUN | 0.441799 | 0.821595 | 1.440090 | 0.001995 | 0.002030 | 0.002186 |
| cancel_after.test | RUN | 1.282474 | 6.649478 | 6.310378 | 0.004584 | 0.004786 | 0.004770 |
| cancel_after_select.test | RUN | 1.303427 | 6.639821 | 6.294089 | 0.004200 | 0.004350 | 0.004606 |
| cancel_at.test | RUN | 1.200422 | 5.617777 | 5.539761 | 0.003908 | 0.004224 | 0.004064 |
| cancel_at_select.test | RUN | 1.193808 | 5.588535 | 5.402405 | 0.003932 | 0.003982 | 0.003843 |
| cancellation_signal.test | LINK | 0.159639 | 0.312157 | 0.383679 | — | — | — |
| cancellation_signal_select.test | LINK | 0.157965 | 0.312036 | 0.390169 | — | — | — |
| cancellation_state.test | LINK | 0.238386 | 0.308871 | 0.385873 | — | — | — |
| cancellation_state_select.test | LINK | 0.235066 | 0.313065 | 0.377804 | — | — | — |
| cancellation_type.test | LINK | 0.185728 | 0.242507 | 0.303722 | — | — | — |
| cancellation_type_select.test | LINK | 0.184580 | 0.248277 | 0.330781 | — | — | — |
| co_composed.test | RUN | 0.183007 | 0.243728 | 0.497900 | 0.001808 | 0.001644 | 0.001758 |
| co_composed_select.test | RUN | 0.182769 | 0.248155 | 0.498000 | 0.001912 | 0.001592 | 0.001726 |
| co_spawn.test | LINK | 0.182055 | 0.245166 | 0.470530 | — | — | — |
| co_spawn_select.test | LINK | 0.184516 | 0.248894 | 0.482022 | — | — | — |
| completion_condition.test | LINK | 0.233240 | 0.387774 | 0.666853 | — | — | — |
| completion_condition_select.test | LINK | 0.233785 | 0.462848 | 0.636715 | — | — | — |
| compose.test | RUN | 1.050014 | 5.172367 | 5.226903 | 0.002230 | 0.002512 | 0.002828 |
| compose_select.test | RUN | 1.051017 | 5.052455 | 5.184923 | 0.002869 | 0.002772 | 0.002748 |
| composed.test | RUN | 0.966888 | 5.081737 | 5.005528 | 0.002426 | 0.002358 | 0.002241 |
| composed_select.test | RUN | 0.977469 | 5.027912 | 4.995128 | 0.002000 | 0.002172 | 0.002421 |
| config.test | RUN | 0.497484 | 3.369295 | 2.192542 | 0.002211 | 0.002270 | 0.002213 |
| config_select.test | RUN | 0.531646 | 3.492609 | 2.580649 | 0.002036 | 0.002224 | 0.002269 |
| connect.test | LINK | 1.786580 | 10.848303 | 10.804411 | — | — | — |
| connect_select.test | LINK | 1.818615 | 10.867350 | 10.892526 | — | — | — |
| connect_pipe.test | RUN | 0.901777 | 4.141872 | 4.005976 | 0.002296 | 0.002307 | 0.002278 |
| connect_pipe_select.test | RUN | 0.933510 | 4.293419 | 4.276736 | 0.002067 | 0.002264 | 0.002137 |
| consign.test | RUN | 0.786815 | 3.998360 | 3.633247 | 0.002164 | 0.002123 | 0.002144 |
| consign_select.test | RUN | 0.807295 | 4.088919 | 3.548535 | 0.002221 | 0.002362 | 0.002076 |
| coroutine.test | LINK | 0.194130 | 0.426422 | 0.549428 | — | — | — |
| coroutine_select.test | LINK | 0.193997 | 0.428067 | 0.563990 | — | — | — |
| deadline_timer.test | RUN | 1.113580 | 5.274257 | 5.215715 | 0.004002 | 0.003977 | 0.004187 |
| deadline_timer_select.test | RUN | 1.134201 | 5.205726 | 5.217610 | 0.003462 | 0.003547 | 0.003988 |
| deferred.test | RUN | 0.195819 | 0.400654 | 0.558660 | 0.002254 | 0.002075 | 0.002262 |
| deferred_select.test | RUN | 0.211850 | 0.401931 | 0.567499 | 0.002154 | 0.002204 | 0.002056 |
| detached.test | LINK | 0.236065 | 0.442208 | 0.623243 | — | — | — |
| detached_select.test | LINK | 0.232236 | 0.445114 | 0.621772 | — | — | — |
| disposition.test | RUN | 0.247254 | 1.024796 | 1.089099 | 0.001712 | 0.002246 | 0.002306 |
| disposition_select.test | RUN | 0.232146 | 1.022322 | 1.097211 | 0.001589 | 0.002257 | 0.002322 |
| error.test | RUN | 0.192208 | 0.980162 | 0.983432 | 0.001734 | 0.002176 | 0.002236 |
| error_select.test | RUN | 0.192888 | 0.987978 | 0.938480 | 0.001611 | 0.002286 | 0.002100 |
| file_base.test | LINK | 0.239025 | 0.826080 | 0.952839 | — | — | — |
| file_base_select.test | LINK | 0.240515 | 0.774811 | 0.733984 | — | — | — |
| fwd_first.test | LINK | 0.532465 | 1.282663 | 1.834042 | — | — | — |
| fwd_last.test | LINK | 0.538669 | 1.169503 | 1.836774 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.215856 | 0.486596 | 0.653410 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.217983 | 0.493309 | 0.649513 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.807978 | 4.167629 | 3.537689 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.804111 | 4.303358 | 3.536581 | — | — | — |
| generic_raw_protocol.test | LINK | 0.805569 | 4.151593 | 3.575877 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.807478 | 4.333764 | 3.582349 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.703175 | 3.528303 | 3.096613 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.709984 | 3.603615 | 3.094873 | — | — | — |
| generic_stream_protocol.test | LINK | 0.756626 | 3.790609 | 3.262605 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.764149 | 3.880283 | 3.275496 | — | — | — |
| high_resolution_timer.test | LINK | 0.352801 | 0.701922 | 1.026808 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.356389 | 0.727285 | 1.053090 | — | — | — |
| immediate.test | LINK | 0.245098 | 0.550004 | 0.636750 | — | — | — |
| immediate_select.test | LINK | 0.247427 | 0.544834 | 0.638952 | — | — | — |
| inline_executor.test | RUN | 0.310001 | 0.846152 | 0.946190 | 0.001738 | 0.001681 | 0.001587 |
| inline_executor_select.test | RUN | 0.299242 | 0.839456 | 0.944608 | 0.001722 | 0.001634 | 0.001671 |
| inline_or_executor.test | RUN | 0.479790 | 2.462779 | 1.797887 | 0.001728 | 0.001685 | 0.001601 |
| inline_or_executor_select.test | RUN | 0.485816 | 2.502414 | 1.990081 | 0.001682 | 0.001804 | 0.001646 |
| io_context.test | RUN | 0.691702 | 3.766556 | 3.110061 | 0.002812 | 0.002594 | 0.002667 |
| io_context_select.test | RUN | 0.691598 | 3.692506 | 3.144335 | 0.002520 | 0.002635 | 0.002561 |
| io_context_strand.test | RUN | 0.628046 | 3.825032 | 4.064174 | 0.002770 | 0.003056 | 0.003265 |
| io_context_strand_select.test | RUN | 0.629533 | 4.018755 | 4.178540 | 0.002526 | 0.002646 | 0.002491 |
| ip_address.test | LINK | 0.253600 | 1.122947 | 1.381424 | — | — | — |
| ip_address_select.test | LINK | 0.259405 | 1.101642 | 1.387453 | — | — | — |
| ip_address_v4.test | LINK | 0.260791 | 1.183168 | 1.503855 | — | — | — |
| ip_address_v4_select.test | LINK | 0.254171 | 1.174493 | 1.526475 | — | — | — |
| ip_address_v6.test | LINK | 0.314570 | 1.155699 | 1.374183 | — | — | — |
| ip_address_v6_select.test | LINK | 0.317034 | 1.033144 | 1.354469 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.218881 | 0.505540 | 0.702794 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.221161 | 0.514302 | 0.699408 | — | — | — |
| ip_basic_resolver.test | LINK | 0.345191 | 0.723157 | 1.056468 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.353959 | 0.758280 | 1.090921 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.125626 | 0.241475 | 0.301435 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.126394 | 0.242451 | 0.299526 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.219062 | 0.502007 | 0.684590 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.220640 | 0.500839 | 0.680036 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.215632 | 0.489572 | 0.660725 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.211358 | 0.490674 | 0.659776 | — | — | — |
| ip_host_name.test | RUN | 0.223948 | 0.650131 | 0.751201 | 0.001564 | 0.001636 | 0.001640 |
| ip_host_name_select.test | RUN | 0.221187 | 0.639860 | 0.755661 | 0.001587 | 0.001704 | 0.001640 |
| ip_icmp.test | RUN | 0.975110 | 7.389566 | 6.469241 | 0.001714 | 0.002066 | 0.001950 |
| ip_icmp_select.test | RUN | 0.969781 | 7.648957 | 6.518854 | 0.001690 | 0.002250 | 0.001738 |
| ip_multicast.test | RUN | 0.585332 | 4.328186 | 4.343917 | 0.001738 | 0.002395 | 0.002382 |
| ip_multicast_select.test | RUN | 0.605133 | 4.308158 | 4.274630 | 0.001804 | 0.002432 | 0.002208 |
| ip_resolver_query_base.test | LINK | 0.146582 | 0.386165 | 0.504073 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.149448 | 0.393454 | 0.481887 | — | — | — |
| ip_tcp.test | RUN | 1.424380 | 12.515654 | 11.678901 | 0.002322 | 0.003279 | 0.003148 |
| ip_tcp_select.test | RUN | 1.441058 | 13.085109 | 11.359906 | 0.002296 | 0.003198 | 0.003177 |
| ip_udp.test | RUN | 1.127560 | 8.906092 | 8.027622 | 0.002272 | 0.002475 | 0.002164 |
| ip_udp_select.test | RUN | 1.214795 | 9.116218 | 7.740593 | 0.002411 | 0.002408 | 0.002030 |
| ip_unicast.test | RUN | 0.802391 | 3.888126 | 3.698556 | 0.002276 | 0.002431 | 0.002221 |
| ip_unicast_select.test | RUN | 0.809185 | 3.966408 | 3.636839 | 0.002064 | 0.002306 | 0.002379 |
| ip_v6_only.test | RUN | 0.830498 | 4.072541 | 3.911286 | 0.002369 | 0.002025 | 0.002468 |
| ip_v6_only_select.test | RUN | 0.853394 | 4.192152 | 3.933172 | 0.002032 | 0.002061 | 0.002118 |
| is_read_buffered.test | RUN | 0.609912 | 1.329328 | 2.178492 | 0.001771 | 0.002144 | 0.002148 |
| is_read_buffered_select.test | RUN | 0.629361 | 1.355673 | 2.244110 | 0.001905 | 0.002172 | 0.001824 |
| is_write_buffered.test | RUN | 0.593528 | 1.307421 | 2.145350 | 0.001817 | 0.001843 | 0.001729 |
| is_write_buffered_select.test | RUN | 0.603294 | 1.344910 | 2.153917 | 0.002103 | 0.002134 | 0.002062 |
| local_basic_endpoint.test | LINK | 0.308178 | 0.737996 | 1.146633 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.326455 | 0.744623 | 1.159236 | — | — | — |
| local_connect_pair.test | LINK | 0.779203 | 4.016238 | 3.706915 | — | — | — |
| local_connect_pair_select.test | LINK | 0.794169 | 4.034576 | 3.678336 | — | — | — |
| local_datagram_protocol.test | LINK | 1.024835 | 5.210157 | 5.128203 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.062613 | 5.201778 | 5.009644 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.062459 | 5.148188 | 4.905429 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.046746 | 5.202510 | 4.867953 | — | — | — |
| local_stream_protocol.test | LINK | 0.989209 | 4.909348 | 4.736018 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.009675 | 4.954491 | 4.679126 | — | — | — |
| placeholders.test | LINK | 0.193634 | 0.387438 | 0.530990 | — | — | — |
| placeholders_select.test | LINK | 0.207317 | 0.385562 | 0.529996 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.527093 | 1.069629 | 1.648470 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.547583 | 1.156913 | 1.974962 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.525967 | 1.104147 | 1.630120 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.540958 | 1.126295 | 1.997353 | — | — | — |
| posix_descriptor_base.test | LINK | 0.220837 | 0.427067 | 0.511471 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.218030 | 0.408900 | 0.505908 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.984244 | 4.939176 | 4.711151 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.016993 | 4.978440 | 4.890446 | — | — | — |
| prepend.test | RUN | 0.799813 | 4.005177 | 3.796756 | 0.001934 | 0.002279 | 0.002161 |
| prepend_select.test | RUN | 0.812322 | 4.142952 | 3.790753 | 0.002268 | 0.002185 | 0.002104 |
| random_access_file.test | LINK | 0.489839 | 0.966734 | 1.268164 | — | — | — |
| random_access_file_select.test | LINK | 0.497475 | 1.048300 | 1.624334 | — | — | — |
| read.test | RUN | 3.864952 | 24.935180 | 21.222586 | 0.003246 | 0.002914 | 0.003082 |
| read_select.test | RUN | 3.859135 | 24.566507 | 21.422226 | 0.003247 | 0.002979 | 0.003157 |
| read_at.test | RUN | 3.704977 | 34.304211 | 28.533569 | 0.003468 | 0.003326 | 0.003091 |
| read_at_select.test | RUN | 3.739234 | 34.209299 | 28.754989 | 0.003186 | 0.003774 | 0.003284 |
| read_until.test | RUN | 1.650719 | 9.514907 | 8.187399 | 0.002497 | 0.002198 | 0.002036 |
| read_until_select.test | RUN | 1.659891 | 9.554115 | 8.516742 | 0.002444 | 0.002502 | 0.002460 |
| readable_pipe.test | LINK | 0.828234 | 4.053516 | 3.728727 | — | — | — |
| readable_pipe_select.test | LINK | 0.844971 | 4.245234 | 3.927418 | — | — | — |
| recycling_allocator.test | RUN | 0.265344 | 0.593558 | 0.756995 | 0.001837 | 0.002148 | 0.002133 |
| recycling_allocator_select.test | RUN | 0.259655 | 0.600753 | 0.813858 | 0.001791 | 0.002158 | 0.002290 |
| redirect_disposition.test | LINK | 1.054068 | 5.659317 | 5.782112 | — | — | — |
| redirect_disposition_select.test | LINK | 1.066241 | 5.636688 | 5.749335 | — | — | — |
| redirect_error.test | LINK | 0.950678 | 4.712407 | 4.978696 | — | — | — |
| redirect_error_select.test | LINK | 0.962856 | 4.700173 | 4.885066 | — | — | — |
| registered_buffer.test | LINK | 0.258908 | 0.486393 | 0.686085 | — | — | — |
| registered_buffer_select.test | LINK | 0.252290 | 0.505699 | 0.697867 | — | — | — |
| signal_set.test | RUN | 0.796526 | 4.010172 | 3.485620 | 0.002189 | 0.002252 | 0.001978 |
| signal_set_select.test | RUN | 0.823037 | 4.119841 | 3.893959 | 0.002200 | 0.002183 | 0.002262 |
| signal_set_base.test | LINK | 0.215047 | 0.389592 | 0.496032 | — | — | — |
| signal_set_base_select.test | LINK | 0.217162 | 0.399141 | 0.501825 | — | — | — |
| socket_base.test | RUN | 1.028566 | 5.849271 | 5.359465 | 0.002029 | 0.002310 | 0.002440 |
| socket_base_select.test | RUN | 1.046282 | 5.712818 | 5.375574 | 0.002574 | 0.002358 | 0.002436 |
| spawn.test | RUN | 1.617633 | 9.462276 | 8.977382 | 0.002303 | 0.002616 | 0.002596 |
| spawn_select.test | RUN | 1.665809 | 9.472810 | 8.995259 | 0.002478 | 0.002514 | 0.002541 |
| static_thread_pool.test | RUN | 0.485163 | 0.954904 | 1.275737 | 0.002064 | 0.002097 | 0.002174 |
| static_thread_pool_select.test | RUN | 0.490321 | 1.035103 | 1.621158 | 0.001826 | 0.001982 | 0.002141 |
| steady_timer.test | LINK | 0.518805 | 1.065057 | 1.746660 | — | — | — |
| steady_timer_select.test | LINK | 0.536820 | 1.109757 | 1.793482 | — | — | — |
| strand.test | RUN | 1.068980 | 5.401788 | 5.344135 | 0.002889 | 0.003106 | 0.003298 |
| strand_select.test | RUN | 1.085456 | 5.376820 | 5.396426 | 0.002916 | 0.002884 | 0.002829 |
| stream_file.test | LINK | 0.474645 | 0.963499 | 1.322897 | — | — | — |
| stream_file_select.test | LINK | 0.497296 | 1.039380 | 1.643818 | — | — | — |
| streambuf.test | RUN | 0.210234 | 0.765031 | 0.942852 | 0.001642 | 0.001591 | 0.002062 |
| streambuf_select.test | RUN | 0.208539 | 0.540231 | 0.870160 | 0.001614 | 0.001603 | 0.001531 |
| system_timer.test | LINK | 0.661888 | 3.531284 | 3.180088 | — | — | — |
| system_timer_select.test | LINK | 0.665659 | 3.441293 | 3.027168 | — | — | — |
| system_context.test | LINK | 0.319880 | 0.651012 | 0.766660 | — | — | — |
| system_context_select.test | LINK | 0.325585 | 0.689492 | 0.957147 | — | — | — |
| system_executor.test | LINK | 0.409034 | 2.025277 | 1.459394 | — | — | — |
| system_executor_select.test | LINK | 0.419827 | 1.979796 | 1.640297 | — | — | — |
| this_coro.test | LINK | 0.124973 | 0.245321 | 0.300896 | — | — | — |
| this_coro_select.test | LINK | 0.123909 | 0.244874 | 0.308660 | — | — | — |
| thread_pool.test | RUN | 0.480650 | 3.484926 | 2.114114 | 0.003432 | 0.004038 | 0.003999 |
| thread_pool_select.test | RUN | 0.494232 | 3.752068 | 2.209244 | 0.003184 | 0.003609 | 0.003189 |
| time_traits.test | LINK | 0.281248 | 0.779192 | 0.990925 | — | — | — |
| time_traits_select.test | LINK | 0.280217 | 0.790130 | 1.041427 | — | — | — |
| ts_buffer.test | LINK | 0.277139 | 0.845917 | 1.061542 | — | — | — |
| ts_buffer_select.test | LINK | 0.268317 | 0.850312 | 1.107354 | — | — | — |
| ts_executor.test | LINK | 0.370429 | 1.149101 | 1.673643 | — | — | — |
| ts_executor_select.test | LINK | 0.378533 | 1.244057 | 2.025818 | — | — | — |
| ts_internet.test | LINK | 0.398913 | 1.276267 | 2.091095 | — | — | — |
| ts_internet_select.test | LINK | 0.406712 | 1.315269 | 2.104902 | — | — | — |
| ts_io_context.test | LINK | 0.326800 | 0.966953 | 1.289279 | — | — | — |
| ts_io_context_select.test | LINK | 0.332570 | 1.040688 | 1.594701 | — | — | — |
| ts_net.test | LINK | 0.474439 | 1.517912 | 2.578523 | — | — | — |
| ts_net_select.test | LINK | 0.477548 | 1.573696 | 2.593251 | — | — | — |
| ts_netfwd.test | LINK | 0.477067 | 1.501370 | 2.586878 | — | — | — |
| ts_netfwd_select.test | LINK | 0.481340 | 1.557174 | 2.644248 | — | — | — |
| ts_socket.test | LINK | 0.401579 | 1.174529 | 2.023293 | — | — | — |
| ts_socket_select.test | LINK | 0.407066 | 1.218300 | 2.045164 | — | — | — |
| ts_timer.test | LINK | 0.392444 | 1.076225 | 1.729645 | — | — | — |
| ts_timer_select.test | LINK | 0.506783 | 1.109783 | 1.761038 | — | — | — |
| use_awaitable.test | LINK | 0.191185 | 0.360938 | 0.498185 | — | — | — |
| use_awaitable_select.test | LINK | 0.197492 | 0.364409 | 0.504202 | — | — | — |
| wait_traits.test | LINK | 0.186167 | 0.367821 | 0.498707 | — | — | — |
| wait_traits_select.test | LINK | 0.187381 | 0.356568 | 0.482353 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.182081 | 0.360770 | 0.503753 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.183393 | 0.357142 | 0.496338 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.184267 | 0.353654 | 0.498659 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.183481 | 0.366716 | 0.504010 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.184671 | 0.360177 | 0.478793 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.185278 | 0.363746 | 0.508448 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.185665 | 0.368070 | 0.483595 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.183394 | 0.351470 | 0.482604 | — | — | — |
| windows_object_handle.test | LINK | 0.483718 | 0.989088 | 1.312314 | — | — | — |
| windows_object_handle_select.test | LINK | 0.505455 | 1.052656 | 1.642773 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.503917 | 1.036618 | 1.431474 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.524406 | 1.123028 | 1.773561 | — | — | — |
| windows_random_access_handle.test | LINK | 0.479258 | 0.986186 | 1.275807 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.500337 | 1.050748 | 1.632605 | — | — | — |
| windows_stream_handle.test | LINK | 0.481966 | 0.977907 | 1.300012 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.503813 | 1.071453 | 1.657213 | — | — | — |
| writable_pipe.test | LINK | 0.836004 | 4.053401 | 3.903414 | — | — | — |
| writable_pipe_select.test | LINK | 0.864319 | 4.244202 | 4.146416 | — | — | — |
| write.test | RUN | 3.719770 | 20.332034 | 21.239799 | 0.003097 | 0.003144 | 0.002648 |
| write_select.test | RUN | 3.733486 | 20.358883 | 21.662432 | 0.003203 | 0.003139 | 0.003210 |
| write_at.test | RUN | 3.629314 | 29.278758 | 27.690373 | 0.003298 | 0.003118 | 0.003218 |
| write_at_select.test | RUN | 3.654945 | 28.774536 | 27.495517 | 0.003396 | 0.003211 | 0.003241 |
| any_executor.test | RUN | 1.293139 | 9.595187 | 8.226751 | 0.003426 | 0.002876 | 0.002608 |
| blocking.test | RUN | 2.487760 | 11.897598 | 17.510025 | 0.009466 | 0.008530 | 0.009624 |
| blocking_adaptation.test | RUN | 1.248640 | 5.221545 | 8.162913 | 0.005323 | 0.005136 | 0.005125 |
| context_as.test | RUN | 0.704723 | 3.625776 | 2.647100 | 0.002346 | 0.002378 | 0.002454 |
| executor.test | RUN | 0.200113 | 0.385101 | 0.532095 | 0.002331 | 0.002244 | 0.002114 |
| inline_exception_handling.test | RUN | 2.534585 | 11.532426 | 16.456023 | 0.006483 | 0.006434 | 0.009638 |
| invocable_archetype.test | RUN | 0.191266 | 0.379816 | 0.512222 | 0.002110 | 0.002154 | 0.002131 |
| mapping.test | RUN | 2.525050 | 10.859128 | 17.476869 | 0.006788 | 0.006692 | 0.006708 |
| outstanding_work.test | RUN | 1.156702 | 4.876055 | 7.805399 | 0.005152 | 0.005053 | 0.004631 |
| prefer_only.test | RUN | 0.424129 | 1.992090 | 1.790383 | 0.002040 | 0.001935 | 0.002148 |
| relationship.test | RUN | 0.962969 | 5.003846 | 7.411208 | 0.003714 | 0.005143 | 0.003708 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.992×, 0.999× | 1.000× |
| clang | 0.990× | 0.989×, 0.991× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.002021s | 0.002024s | 0.001975s | byte equality observed |
| any_completion_executor_select.test | 5 | 0.001998s | 0.002028s | 0.001983s | byte equality observed |
| any_completion_handler.test | 9 | 0.001604s | 0.001620s | 0.001591s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001621s | 0.001575s | 0.001604s | byte equality observed |
| any_io_executor.test | 3 | 0.002018s | 0.002026s | 0.001974s | byte equality observed |
| any_io_executor_select.test | 4 | 0.002015s | 0.002041s | 0.001994s | byte equality observed |
| append.test | 9 | 0.001530s | 0.001514s | 0.001508s | byte equality observed |
| append_select.test | 7 | 0.001505s | 0.001517s | 0.001499s | byte equality observed |
| as_tuple.test | 8 | 0.001640s | 0.001669s | 0.001635s | byte equality observed |
| as_tuple_select.test | 9 | 0.001556s | 0.001546s | 0.001539s | byte equality observed |
| bind_allocator.test | 1 | 0.001948s | 0.002033s | 0.001857s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001752s | 0.001695s | 0.001732s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001439s | 0.001423s | 0.001442s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001328s | 0.001324s | 0.001321s | byte equality observed |
| bind_executor.test | 1 | 0.002024s | 0.001971s | 0.001984s | byte equality observed |
| bind_executor_select.test | 1 | 0.002301s | 0.002223s | 0.002299s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001397s | 0.001359s | 0.001359s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001404s | 0.001376s | 0.001341s | byte equality observed |
| buffer.test | 10 | 0.001367s | 0.001333s | 0.001326s | byte equality observed |
| buffer_select.test | 10 | 0.001324s | 0.001330s | 0.001329s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001718s | 0.001743s | 0.001716s | byte equality observed |
| buffered_read_stream_select.test | 9 | 0.001722s | 0.001693s | 0.001682s | byte equality observed |
| buffered_stream.test | 10 | 0.001709s | 0.001712s | 0.001704s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001712s | 0.001700s | 0.001669s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001712s | 0.001704s | 0.001719s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001674s | 0.001656s | 0.001642s | byte equality observed |
| buffers_iterator.test | 10 | 0.001321s | 0.001305s | 0.001302s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001281s | 0.001256s | 0.001279s | byte equality observed |
| cancel_after.test | 1 | 0.003911s | 0.003835s | 0.004043s | byte equality observed |
| cancel_after_select.test | 1 | 0.003304s | 0.003290s | 0.003324s | byte equality observed |
| cancel_at.test | 1 | 0.004212s | 0.004079s | 0.004063s | byte equality observed |
| cancel_at_select.test | 1 | 0.004016s | 0.003990s | 0.004062s | byte equality observed |
| co_composed.test | 10 | 0.001331s | 0.001316s | 0.001363s | byte equality observed |
| co_composed_select.test | 10 | 0.001267s | 0.001269s | 0.001289s | byte equality observed |
| compose.test | 1 | 0.002064s | 0.002018s | 0.002047s | byte equality observed |
| compose_select.test | 1 | 0.001698s | 0.001734s | 0.001695s | byte equality observed |
| composed.test | 1 | 0.002356s | 0.002349s | 0.002326s | byte equality observed |
| composed_select.test | 1 | 0.001858s | 0.001807s | 0.001868s | byte equality observed |
| config.test | 10 | 0.001401s | 0.001410s | 0.001424s | byte equality observed |
| config_select.test | 7 | 0.001423s | 0.001351s | 0.001377s | byte equality observed |
| connect_pipe.test | 10 | 0.001434s | 0.001428s | 0.001421s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001400s | 0.001363s | 0.001426s | byte equality observed |
| consign.test | 10 | 0.001374s | 0.001407s | 0.001394s | byte equality observed |
| consign_select.test | 10 | 0.001344s | 0.001377s | 0.001368s | byte equality observed |
| deadline_timer.test | 1 | 0.002894s | 0.002925s | 0.002894s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002612s | 0.002641s | 0.002661s | byte equality observed |
| deferred.test | 10 | 0.001231s | 0.001232s | 0.001261s | byte equality observed |
| deferred_select.test | 10 | 0.001191s | 0.001196s | 0.001215s | byte equality observed |
| disposition.test | 10 | 0.001247s | 0.001267s | 0.001287s | byte equality observed |
| disposition_select.test | 10 | 0.001240s | 0.001273s | 0.001271s | byte equality observed |
| error.test | 10 | 0.001233s | 0.001236s | 0.001247s | byte equality observed |
| error_select.test | 10 | 0.001232s | 0.001232s | 0.001243s | byte equality observed |
| inline_executor.test | 10 | 0.001256s | 0.001258s | 0.001248s | byte equality observed |
| inline_executor_select.test | 10 | 0.001262s | 0.001252s | 0.001241s | byte equality observed |
| inline_or_executor.test | 10 | 0.001264s | 0.001265s | 0.001238s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001265s | 0.001257s | 0.001234s | byte equality observed |
| io_context.test | 1 | 0.002285s | 0.002238s | 0.002242s | byte equality observed |
| io_context_select.test | 1 | 0.002640s | 0.002635s | 0.002631s | byte equality observed |
| io_context_strand.test | 1 | 0.002659s | 0.002621s | 0.002613s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002376s | 0.002387s | 0.002433s | byte equality observed |
| ip_host_name.test | 10 | 0.001267s | 0.001268s | 0.001262s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001226s | 0.001223s | 0.001218s | byte equality observed |
| ip_icmp.test | 10 | 0.001263s | 0.001268s | 0.001250s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001255s | 0.001270s | 0.001245s | byte equality observed |
| ip_multicast.test | 10 | 0.001356s | 0.001355s | 0.001355s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001327s | 0.001336s | 0.001334s | byte equality observed |
| ip_tcp.test | 10 | 0.001860s | 0.001859s | 0.001858s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001780s | 0.001775s | 0.001781s | byte equality observed |
| ip_udp.test | 10 | 0.001368s | 0.001374s | 0.001361s | byte equality observed |
| ip_udp_select.test | 10 | 0.001366s | 0.001358s | 0.001351s | byte equality observed |
| ip_unicast.test | 10 | 0.001322s | 0.001319s | 0.001323s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001294s | 0.001309s | 0.001295s | byte equality observed |
| ip_v6_only.test | 10 | 0.001319s | 0.001337s | 0.001325s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001298s | 0.001332s | 0.001304s | byte equality observed |
| is_read_buffered.test | 10 | 0.001220s | 0.001240s | 0.001209s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001279s | 0.001321s | 0.001210s | byte equality observed |
| is_write_buffered.test | 10 | 0.001357s | 0.001292s | 0.001213s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001304s | 0.001292s | 0.001213s | byte equality observed |
| prepend.test | 10 | 0.001413s | 0.001442s | 0.001296s | byte equality observed |
| prepend_select.test | 10 | 0.001358s | 0.001380s | 0.001268s | byte equality observed |
| read.test | 10 | 0.001940s | 0.001870s | 0.001830s | byte equality observed |
| read_at.test | 9 | 0.002298s | 0.002340s | 0.002199s | byte equality observed |
| read_at_select.test | 9 | 0.002284s | 0.002349s | 0.002190s | byte equality observed |
| read_select.test | 10 | 0.001894s | 0.001850s | 0.001816s | byte equality observed |
| read_until.test | 10 | 0.001519s | 0.001536s | 0.001515s | byte equality observed |
| read_until_select.test | 10 | 0.001577s | 0.001508s | 0.001544s | byte equality observed |
| recycling_allocator.test | 6 | 0.001262s | 0.001283s | 0.001304s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001281s | 0.001346s | 0.001266s | byte equality observed |
| signal_set.test | 10 | 0.001340s | 0.001373s | 0.001285s | byte equality observed |
| signal_set_select.test | 10 | 0.001337s | 0.001329s | 0.001324s | byte equality observed |
| socket_base.test | 10 | 0.001503s | 0.001462s | 0.001444s | byte equality observed |
| socket_base_select.test | 10 | 0.001467s | 0.001513s | 0.001430s | byte equality observed |
| spawn.test | 10 | 0.001571s | 0.001592s | 0.001563s | byte equality observed |
| spawn_select.test | 10 | 0.001542s | 0.001556s | 0.001568s | byte equality observed |
| static_thread_pool.test | 10 | 0.001311s | 0.001289s | 0.001290s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001259s | 0.001225s | 0.001244s | byte equality observed |
| strand.test | 1 | 0.002354s | 0.002411s | 0.002439s | byte equality observed |
| strand_select.test | 1 | 0.001982s | 0.001988s | 0.002034s | byte equality observed |
| streambuf.test | 8 | 0.001332s | 0.001339s | 0.001302s | byte equality observed |
| streambuf_select.test | 10 | 0.001326s | 0.001356s | 0.001313s | byte equality observed |
| thread_pool.test | 4 | 0.002883s | 0.002873s | 0.002862s | byte equality observed |
| thread_pool_select.test | 5 | 0.002855s | 0.002814s | 0.002830s | byte equality observed |
| write.test | 10 | 0.001976s | 0.001914s | 0.001888s | byte equality observed |
| write_at.test | 9 | 0.002049s | 0.002050s | 0.002002s | byte equality observed |
| write_at_select.test | 9 | 0.002117s | 0.002100s | 0.002021s | byte equality observed |
| write_select.test | 10 | 0.001948s | 0.001869s | 0.001919s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
