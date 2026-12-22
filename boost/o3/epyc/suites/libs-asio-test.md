# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 1.015726 | 5.118078 | 5.193228 | 0.002754 | 0.003024 | 0.002786 |
| any_completion_executor_select.test | RUN | 1.045034 | 5.028738 | 5.533407 | 0.003030 | 0.002853 | 0.002639 |
| any_completion_handler.test | RUN | 0.975975 | 4.511978 | 4.702601 | 0.002283 | 0.002192 | 0.002154 |
| any_completion_handler_select.test | RUN | 1.058324 | 4.788331 | 5.017054 | 0.002068 | 0.002412 | 0.002346 |
| any_io_executor.test | RUN | 1.054128 | 5.480442 | 5.593179 | 0.002836 | 0.002751 | 0.003080 |
| any_io_executor_select.test | RUN | 1.076165 | 5.413129 | 5.958883 | 0.002503 | 0.002724 | 0.002522 |
| append.test | RUN | 0.800061 | 4.205571 | 4.218742 | 0.001870 | 0.002288 | 0.002102 |
| append_select.test | RUN | 0.823955 | 4.409696 | 4.255636 | 0.001815 | 0.002151 | 0.002172 |
| as_tuple.test | RUN | 1.068033 | 5.232677 | 5.809134 | 0.002082 | 0.002170 | 0.002167 |
| as_tuple_select.test | RUN | 1.078848 | 5.193906 | 5.831835 | 0.001763 | 0.002154 | 0.002135 |
| associated_allocator.test | LINK | 0.230952 | 0.456099 | 0.717758 | — | — | — |
| associated_allocator_select.test | LINK | 0.240800 | 0.467086 | 0.726136 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.257908 | 0.532419 | 0.781208 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.258002 | 0.543710 | 0.771567 | — | — | — |
| associated_executor.test | LINK | 0.372288 | 0.911450 | 1.254434 | — | — | — |
| associated_executor_select.test | LINK | 0.376166 | 0.898453 | 1.215218 | — | — | — |
| associated_immediate_executor.test | LINK | 0.344960 | 0.811025 | 1.147656 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.350919 | 0.820955 | 1.070202 | — | — | — |
| associator.test | LINK | 0.191669 | 0.399821 | 0.599613 | — | — | — |
| associator_select.test | LINK | 0.192225 | 0.396763 | 0.572490 | — | — | — |
| awaitable.test | LINK | 0.192318 | 0.391837 | 0.566331 | — | — | — |
| awaitable_select.test | LINK | 0.199192 | 0.381003 | 0.576700 | — | — | — |
| basic_datagram_socket.test | LINK | 0.576366 | 1.220591 | 2.274484 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.585884 | 1.271242 | 2.261772 | — | — | — |
| basic_deadline_timer.test | LINK | 0.683220 | 1.495616 | 2.597766 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.706477 | 1.539748 | 2.643701 | — | — | — |
| basic_file.test | LINK | 0.194719 | 0.405356 | 0.570092 | — | — | — |
| basic_file_select.test | LINK | 0.188923 | 0.416562 | 0.569796 | — | — | — |
| basic_random_access_file.test | LINK | 0.199355 | 0.399925 | 0.554762 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.190588 | 0.407255 | 0.555432 | — | — | — |
| basic_raw_socket.test | LINK | 0.583197 | 1.246562 | 2.310332 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.591857 | 1.271228 | 2.357376 | — | — | — |
| basic_readable_pipe.test | LINK | 0.562639 | 1.181500 | 1.951104 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.591082 | 1.268248 | 2.426120 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.571308 | 1.226589 | 2.287448 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.587387 | 1.266334 | 2.351480 | — | — | — |
| basic_signal_set.test | LINK | 0.533909 | 1.164966 | 1.710605 | — | — | — |
| basic_signal_set_select.test | LINK | 0.561064 | 1.225497 | 2.229236 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.572857 | 1.254929 | 2.274713 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.572651 | 1.273234 | 2.223953 | — | — | — |
| basic_stream_file.test | LINK | 0.188854 | 0.387742 | 0.608747 | — | — | — |
| basic_stream_file_select.test | LINK | 0.197087 | 0.388667 | 0.598800 | — | — | — |
| basic_stream_socket.test | LINK | 0.582157 | 1.244030 | 2.210611 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.591587 | 1.311196 | 2.347092 | — | — | — |
| basic_streambuf.test | LINK | 0.288676 | 0.581468 | 0.869765 | — | — | — |
| basic_streambuf_select.test | LINK | 0.292450 | 0.589194 | 0.896856 | — | — | — |
| basic_waitable_timer.test | LINK | 0.538581 | 1.159619 | 2.116705 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.562448 | 1.194570 | 2.164826 | — | — | — |
| basic_writable_pipe.test | LINK | 0.566864 | 1.199848 | 1.941553 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.595190 | 1.273423 | 2.340905 | — | — | — |
| bind_allocator.test | RUN | 0.914191 | 4.397762 | 4.564034 | 0.002366 | 0.002697 | 0.002324 |
| bind_allocator_select.test | RUN | 0.934079 | 4.488729 | 4.618496 | 0.002276 | 0.002506 | 0.001804 |
| bind_cancellation_slot.test | RUN | 0.929001 | 4.456021 | 4.729574 | 0.001635 | 0.001798 | 0.001458 |
| bind_cancellation_slot_select.test | RUN | 0.945749 | 4.462782 | 4.390509 | 0.001624 | 0.001692 | 0.001438 |
| bind_executor.test | RUN | 0.585241 | 3.047262 | 2.678017 | 0.002283 | 0.002872 | 0.002746 |
| bind_executor_select.test | RUN | 0.594196 | 3.287645 | 3.051611 | 0.002224 | 0.002654 | 0.002550 |
| bind_immediate_executor.test | RUN | 0.451705 | 2.715960 | 2.034459 | 0.001699 | 0.001604 | 0.001348 |
| bind_immediate_executor_select.test | RUN | 0.462925 | 2.591926 | 2.001053 | 0.001643 | 0.001548 | 0.001424 |
| buffer.test | RUN | 0.290637 | 1.066824 | 1.095876 | 0.001593 | 0.001576 | 0.001289 |
| buffer_select.test | RUN | 0.291966 | 1.076584 | 1.076700 | 0.001654 | 0.001582 | 0.001374 |
| buffer_registration.test | LINK | 0.219269 | 0.531434 | 0.618898 | — | — | — |
| buffer_registration_select.test | LINK | 0.225343 | 0.537565 | 0.651593 | — | — | — |
| buffered_read_stream.test | RUN | 0.960267 | 7.038943 | 7.060236 | 0.001918 | 0.002838 | 0.002608 |
| buffered_read_stream_select.test | RUN | 0.993285 | 7.397960 | 6.503753 | 0.001938 | 0.002595 | 0.002238 |
| buffered_stream.test | RUN | 1.872481 | 10.643878 | 10.958512 | 0.002374 | 0.002852 | 0.002900 |
| buffered_stream_select.test | RUN | 1.994765 | 10.665183 | 10.665694 | 0.002272 | 0.002666 | 0.002760 |
| buffered_write_stream.test | RUN | 1.778875 | 9.165470 | 9.705334 | 0.002714 | 0.002654 | 0.002632 |
| buffered_write_stream_select.test | RUN | 1.809461 | 9.279688 | 9.089290 | 0.002394 | 0.002632 | 0.002517 |
| buffers_iterator.test | RUN | 0.480029 | 0.923205 | 1.686459 | 0.001967 | 0.002210 | 0.002110 |
| buffers_iterator_select.test | RUN | 0.482141 | 0.924714 | 1.665117 | 0.002188 | 0.002206 | 0.001894 |
| cancel_after.test | RUN | 1.365950 | 7.112462 | 7.057558 | 0.004428 | 0.004197 | 0.004032 |
| cancel_after_select.test | RUN | 1.383329 | 7.107680 | 6.965439 | 0.004102 | 0.004192 | 0.003972 |
| cancel_at.test | RUN | 1.260675 | 5.808824 | 6.204963 | 0.004010 | 0.003953 | 0.003531 |
| cancel_at_select.test | RUN | 1.205538 | 5.587965 | 6.172953 | 0.003853 | 0.003780 | 0.003252 |
| cancellation_signal.test | LINK | 0.154934 | 0.313235 | 0.416889 | — | — | — |
| cancellation_signal_select.test | LINK | 0.155090 | 0.316730 | 0.418822 | — | — | — |
| cancellation_state.test | LINK | 0.239641 | 0.322871 | 0.413611 | — | — | — |
| cancellation_state_select.test | LINK | 0.229698 | 0.319180 | 0.428321 | — | — | — |
| cancellation_type.test | LINK | 0.193336 | 0.252964 | 0.363375 | — | — | — |
| cancellation_type_select.test | LINK | 0.198818 | 0.254680 | 0.542982 | — | — | — |
| co_composed.test | RUN | 0.190732 | 0.249123 | 0.576228 | 0.001783 | 0.001499 | 0.001829 |
| co_composed_select.test | RUN | 0.191811 | 0.249181 | 0.561993 | 0.001794 | 0.001445 | 0.001684 |
| co_spawn.test | LINK | 0.190907 | 0.247706 | 0.584427 | — | — | — |
| co_spawn_select.test | LINK | 0.195635 | 0.251936 | 0.578541 | — | — | — |
| completion_condition.test | LINK | 0.243603 | 0.403319 | 0.759628 | — | — | — |
| completion_condition_select.test | LINK | 0.244649 | 0.530768 | 0.814217 | — | — | — |
| compose.test | RUN | 1.114824 | 5.358834 | 6.191447 | 0.002570 | 0.002503 | 0.002584 |
| compose_select.test | RUN | 1.132998 | 5.439717 | 5.992873 | 0.002098 | 0.002254 | 0.002712 |
| composed.test | RUN | 1.074986 | 5.372228 | 5.930915 | 0.002239 | 0.002575 | 0.002307 |
| composed_select.test | RUN | 1.073742 | 5.262328 | 5.891249 | 0.002092 | 0.002032 | 0.002052 |
| config.test | RUN | 0.511097 | 3.408752 | 2.533081 | 0.002160 | 0.002205 | 0.002042 |
| config_select.test | RUN | 0.569055 | 3.752549 | 3.169524 | 0.002134 | 0.002174 | 0.001968 |
| connect.test | LINK | 1.945238 | 11.414299 | 11.900454 | — | — | — |
| connect_select.test | LINK | 1.950638 | 11.376344 | 11.782942 | — | — | — |
| connect_pipe.test | RUN | 0.950863 | 4.284046 | 4.501754 | 0.001942 | 0.002142 | 0.002242 |
| connect_pipe_select.test | RUN | 0.983781 | 4.426877 | 5.027847 | 0.002152 | 0.002110 | 0.002335 |
| consign.test | RUN | 0.834993 | 4.160069 | 4.314011 | 0.001946 | 0.001880 | 0.002180 |
| consign_select.test | RUN | 0.854906 | 4.265998 | 4.298497 | 0.002076 | 0.002162 | 0.002002 |
| coroutine.test | LINK | 0.199766 | 0.461938 | 0.612205 | — | — | — |
| coroutine_select.test | LINK | 0.202338 | 0.446370 | 0.640119 | — | — | — |
| deadline_timer.test | RUN | 1.191893 | 5.528510 | 6.105896 | 0.003684 | 0.003599 | 0.003945 |
| deadline_timer_select.test | RUN | 1.206463 | 5.461314 | 6.073884 | 0.002936 | 0.003257 | 0.003422 |
| deferred.test | RUN | 0.206193 | 0.401051 | 0.611524 | 0.002134 | 0.002140 | 0.002080 |
| deferred_select.test | RUN | 0.225529 | 0.444220 | 0.614932 | 0.001851 | 0.001728 | 0.002127 |
| detached.test | LINK | 0.243736 | 0.480624 | 0.686628 | — | — | — |
| detached_select.test | LINK | 0.238222 | 0.463087 | 0.691177 | — | — | — |
| disposition.test | RUN | 0.284514 | 1.059579 | 1.217079 | 0.001604 | 0.002296 | 0.001858 |
| disposition_select.test | RUN | 0.219382 | 1.071657 | 1.212919 | 0.001786 | 0.002256 | 0.002250 |
| error.test | RUN | 0.194927 | 1.041177 | 1.082843 | 0.001684 | 0.002138 | 0.001940 |
| error_select.test | RUN | 0.190490 | 1.032200 | 1.105315 | 0.001545 | 0.002243 | 0.001973 |
| file_base.test | LINK | 0.234530 | 0.849590 | 1.076573 | — | — | — |
| file_base_select.test | LINK | 0.236342 | 0.862254 | 1.015170 | — | — | — |
| fwd_first.test | LINK | 0.526574 | 1.425537 | 2.044285 | — | — | — |
| fwd_last.test | LINK | 0.537951 | 1.255851 | 2.017833 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.202300 | 0.511162 | 0.752521 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.204753 | 0.504777 | 0.763939 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.803184 | 4.125184 | 3.804799 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.804134 | 4.328213 | 3.796894 | — | — | — |
| generic_raw_protocol.test | LINK | 0.805873 | 4.107927 | 3.760060 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.814585 | 4.281574 | 3.779962 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.706012 | 3.471970 | 3.245482 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.706946 | 3.560378 | 3.248582 | — | — | — |
| generic_stream_protocol.test | LINK | 0.743252 | 3.765237 | 3.497904 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.757451 | 3.878626 | 3.603064 | — | — | — |
| high_resolution_timer.test | LINK | 0.337380 | 0.735251 | 1.176390 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.349311 | 0.754428 | 1.211057 | — | — | — |
| immediate.test | LINK | 0.247185 | 0.562956 | 0.716230 | — | — | — |
| immediate_select.test | LINK | 0.245372 | 0.566697 | 0.723159 | — | — | — |
| inline_executor.test | RUN | 0.295814 | 0.888635 | 1.058757 | 0.001621 | 0.001520 | 0.001539 |
| inline_executor_select.test | RUN | 0.293442 | 0.856937 | 1.047677 | 0.001615 | 0.001558 | 0.001566 |
| inline_or_executor.test | RUN | 0.487330 | 2.463453 | 1.976013 | 0.001680 | 0.001600 | 0.001536 |
| inline_or_executor_select.test | RUN | 0.496827 | 2.550699 | 2.219506 | 0.001631 | 0.001575 | 0.001553 |
| io_context.test | RUN | 0.704622 | 3.742829 | 3.478787 | 0.002661 | 0.002610 | 0.002531 |
| io_context_select.test | RUN | 0.714016 | 3.714241 | 3.479115 | 0.002561 | 0.002476 | 0.002214 |
| io_context_strand.test | RUN | 0.630969 | 4.116705 | 4.080539 | 0.002637 | 0.002798 | 0.002815 |
| io_context_strand_select.test | RUN | 0.644209 | 4.303658 | 4.022290 | 0.002457 | 0.002805 | 0.002869 |
| ip_address.test | LINK | 0.238234 | 1.195666 | 1.693002 | — | — | — |
| ip_address_select.test | LINK | 0.246236 | 1.207435 | 1.645586 | — | — | — |
| ip_address_v4.test | LINK | 0.251424 | 1.269560 | 1.458970 | — | — | — |
| ip_address_v4_select.test | LINK | 0.267935 | 1.280044 | 1.250370 | — | — | — |
| ip_address_v6.test | LINK | 0.318118 | 1.283313 | 1.223248 | — | — | — |
| ip_address_v6_select.test | LINK | 0.320356 | 1.058462 | 1.210274 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.216100 | 0.517904 | 0.795302 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.218663 | 0.519270 | 0.787000 | — | — | — |
| ip_basic_resolver.test | LINK | 0.337626 | 0.745192 | 1.164984 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.352626 | 0.771231 | 1.193705 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.119372 | 0.244886 | 0.336261 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.118863 | 0.249463 | 0.336581 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.210337 | 0.507111 | 0.784963 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.212435 | 0.504786 | 0.773664 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.207823 | 0.488056 | 0.724534 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.205626 | 0.485103 | 0.750501 | — | — | — |
| ip_host_name.test | RUN | 0.218577 | 0.655905 | 0.814554 | 0.001508 | 0.002848 | 0.001376 |
| ip_host_name_select.test | RUN | 0.219575 | 0.650230 | 0.806763 | 0.001469 | 0.001487 | 0.001435 |
| ip_icmp.test | RUN | 0.998645 | 7.543278 | 8.187325 | 0.001610 | 0.001909 | 0.001936 |
| ip_icmp_select.test | RUN | 0.982644 | 7.945892 | 8.049427 | 0.001556 | 0.001937 | 0.002048 |
| ip_multicast.test | RUN | 0.596001 | 4.571969 | 5.030647 | 0.001660 | 0.002194 | 0.002180 |
| ip_multicast_select.test | RUN | 0.603417 | 4.555215 | 4.958984 | 0.001696 | 0.002266 | 0.002341 |
| ip_resolver_query_base.test | LINK | 0.144347 | 0.422387 | 0.566384 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.137773 | 0.429929 | 0.590657 | — | — | — |
| ip_tcp.test | RUN | 1.486809 | 12.968154 | 12.617192 | 0.002284 | 0.002896 | 0.002623 |
| ip_tcp_select.test | RUN | 1.463765 | 13.477956 | 12.301477 | 0.002211 | 0.003129 | 0.002648 |
| ip_udp.test | RUN | 1.082937 | 9.217538 | 8.829286 | 0.001758 | 0.002320 | 0.002187 |
| ip_udp_select.test | RUN | 1.067984 | 9.399055 | 8.663623 | 0.002359 | 0.002283 | 0.002491 |
| ip_unicast.test | RUN | 0.888515 | 4.130553 | 4.377408 | 0.002195 | 0.002349 | 0.002532 |
| ip_unicast_select.test | RUN | 0.884805 | 4.204668 | 4.421292 | 0.001423 | 0.002074 | 0.002154 |
| ip_v6_only.test | RUN | 0.907085 | 4.296241 | 4.627330 | 0.001981 | 0.002153 | 0.002200 |
| ip_v6_only_select.test | RUN | 0.920525 | 4.478982 | 4.563401 | 0.002239 | 0.001959 | 0.002258 |
| is_read_buffered.test | RUN | 0.629764 | 1.363886 | 2.477087 | 0.001896 | 0.002168 | 0.002127 |
| is_read_buffered_select.test | RUN | 0.646107 | 1.431387 | 2.620565 | 0.001784 | 0.001925 | 0.002028 |
| is_write_buffered.test | RUN | 0.636093 | 1.368189 | 2.591882 | 0.001860 | 0.001542 | 0.001657 |
| is_write_buffered_select.test | RUN | 0.659792 | 1.439120 | 2.580645 | 0.002001 | 0.002250 | 0.001810 |
| local_basic_endpoint.test | LINK | 0.331114 | 0.749539 | 1.416857 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.331850 | 0.756890 | 1.446968 | — | — | — |
| local_connect_pair.test | LINK | 0.817142 | 4.264980 | 4.220526 | — | — | — |
| local_connect_pair_select.test | LINK | 0.851866 | 4.173771 | 4.236844 | — | — | — |
| local_datagram_protocol.test | LINK | 1.108387 | 5.411650 | 5.823546 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.120883 | 5.559661 | 5.667262 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.115313 | 5.392884 | 5.677221 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.113445 | 5.479356 | 5.628865 | — | — | — |
| local_stream_protocol.test | LINK | 1.040294 | 5.155199 | 5.403745 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.058363 | 5.178963 | 5.416001 | — | — | — |
| placeholders.test | LINK | 0.221468 | 0.431891 | 0.655937 | — | — | — |
| placeholders_select.test | LINK | 0.209574 | 0.418022 | 0.591946 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.558722 | 1.147658 | 1.876279 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.579482 | 1.239103 | 2.372333 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.563187 | 1.194746 | 1.892090 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.584088 | 1.225014 | 2.401422 | — | — | — |
| posix_descriptor_base.test | LINK | 0.228543 | 0.456403 | 0.639636 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.227852 | 0.456257 | 0.612000 | — | — | — |
| posix_stream_descriptor.test | LINK | 1.064170 | 5.160009 | 5.272140 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.084719 | 5.357079 | 5.547829 | — | — | — |
| prepend.test | RUN | 0.836171 | 4.213427 | 4.285269 | 0.001827 | 0.002152 | 0.002112 |
| prepend_select.test | RUN | 0.854023 | 4.299498 | 4.310699 | 0.002130 | 0.001994 | 0.001981 |
| random_access_file.test | LINK | 0.502352 | 1.054705 | 1.507528 | — | — | — |
| random_access_file_select.test | LINK | 0.526772 | 1.124731 | 2.012893 | — | — | — |
| read.test | RUN | 4.068565 | 25.484056 | 23.463502 | 0.003088 | 0.002995 | 0.002977 |
| read_select.test | RUN | 4.128598 | 25.559675 | 24.022394 | 0.003034 | 0.002913 | 0.002616 |
| read_at.test | RUN | 3.947201 | 34.591533 | 33.097959 | 0.003411 | 0.003542 | 0.003561 |
| read_at_select.test | RUN | 3.948595 | 34.557477 | 33.681767 | 0.003639 | 0.003646 | 0.003111 |
| read_until.test | RUN | 1.761866 | 10.319251 | 8.551231 | 0.002354 | 0.002298 | 0.002208 |
| read_until_select.test | RUN | 1.829447 | 10.397545 | 9.034442 | 0.002285 | 0.002545 | 0.002032 |
| readable_pipe.test | LINK | 0.903162 | 4.272201 | 4.164902 | — | — | — |
| readable_pipe_select.test | LINK | 0.861702 | 4.516583 | 4.537861 | — | — | — |
| recycling_allocator.test | RUN | 0.271415 | 0.686577 | 0.905499 | 0.001910 | 0.002056 | 0.002222 |
| recycling_allocator_select.test | RUN | 0.270620 | 0.676711 | 0.902731 | 0.001834 | 0.002114 | 0.002014 |
| redirect_disposition.test | LINK | 1.125931 | 6.005312 | 6.536506 | — | — | — |
| redirect_disposition_select.test | LINK | 1.168824 | 6.012081 | 6.547981 | — | — | — |
| redirect_error.test | LINK | 1.029155 | 4.957978 | 5.727855 | — | — | — |
| redirect_error_select.test | LINK | 1.066669 | 4.869361 | 5.689147 | — | — | — |
| registered_buffer.test | LINK | 0.264780 | 0.571614 | 0.833061 | — | — | — |
| registered_buffer_select.test | LINK | 0.266109 | 0.556372 | 0.847543 | — | — | — |
| signal_set.test | RUN | 0.847118 | 4.163873 | 3.923824 | 0.002103 | 0.002216 | 0.002114 |
| signal_set_select.test | RUN | 0.880496 | 4.330850 | 4.479526 | 0.002056 | 0.002193 | 0.002091 |
| signal_set_base.test | LINK | 0.217862 | 0.431117 | 0.638683 | — | — | — |
| signal_set_base_select.test | LINK | 0.219635 | 0.417429 | 0.640306 | — | — | — |
| socket_base.test | RUN | 1.105357 | 6.242882 | 6.253720 | 0.002270 | 0.002083 | 0.002413 |
| socket_base_select.test | RUN | 1.108238 | 6.123595 | 6.058253 | 0.002300 | 0.002128 | 0.002308 |
| spawn.test | RUN | 1.766734 | 9.741684 | 9.923006 | 0.002091 | 0.002508 | 0.002510 |
| spawn_select.test | RUN | 1.799658 | 9.776678 | 9.910569 | 0.002336 | 0.002577 | 0.002458 |
| static_thread_pool.test | RUN | 0.476040 | 1.001156 | 1.514038 | 0.002193 | 0.002065 | 0.001962 |
| static_thread_pool_select.test | RUN | 0.516884 | 1.094002 | 1.972192 | 0.001668 | 0.001914 | 0.002078 |
| steady_timer.test | LINK | 0.545054 | 1.144735 | 2.136572 | — | — | — |
| steady_timer_select.test | LINK | 0.562510 | 1.202219 | 2.125468 | — | — | — |
| strand.test | RUN | 1.152457 | 5.663502 | 6.306361 | 0.002750 | 0.003099 | 0.002948 |
| strand_select.test | RUN | 1.170691 | 5.599147 | 6.183368 | 0.002162 | 0.002442 | 0.003196 |
| stream_file.test | LINK | 0.497523 | 1.037372 | 1.549796 | — | — | — |
| stream_file_select.test | LINK | 0.526754 | 1.139580 | 2.065174 | — | — | — |
| streambuf.test | RUN | 0.302080 | 0.877079 | 1.071951 | 0.001517 | 0.001970 | 0.002113 |
| streambuf_select.test | RUN | 0.215558 | 0.741737 | 1.035516 | 0.001485 | 0.001517 | 0.002090 |
| system_timer.test | LINK | 0.673666 | 3.497488 | 3.738979 | — | — | — |
| system_timer_select.test | LINK | 0.682054 | 3.451375 | 3.363635 | — | — | — |
| system_context.test | LINK | 0.307261 | 0.642738 | 0.837620 | — | — | — |
| system_context_select.test | LINK | 0.325114 | 0.699143 | 1.091288 | — | — | — |
| system_executor.test | LINK | 0.408867 | 1.996897 | 1.607731 | — | — | — |
| system_executor_select.test | LINK | 0.414804 | 1.989039 | 1.823024 | — | — | — |
| this_coro.test | LINK | 0.116444 | 0.244943 | 0.336223 | — | — | — |
| this_coro_select.test | LINK | 0.117551 | 0.253996 | 0.325419 | — | — | — |
| thread_pool.test | RUN | 0.477936 | 3.425694 | 2.560687 | 0.003190 | 0.003896 | 0.003862 |
| thread_pool_select.test | RUN | 0.489828 | 3.808917 | 2.922823 | 0.003280 | 0.004063 | 0.003664 |
| time_traits.test | LINK | 0.261143 | 0.863878 | 1.222496 | — | — | — |
| time_traits_select.test | LINK | 0.261279 | 0.832667 | 1.241962 | — | — | — |
| ts_buffer.test | LINK | 0.254676 | 0.907621 | 1.302825 | — | — | — |
| ts_buffer_select.test | LINK | 0.257330 | 0.879931 | 1.301558 | — | — | — |
| ts_executor.test | LINK | 0.355220 | 1.250566 | 1.931116 | — | — | — |
| ts_executor_select.test | LINK | 0.372400 | 1.291735 | 2.528963 | — | — | — |
| ts_internet.test | LINK | 0.383797 | 1.354981 | 2.561724 | — | — | — |
| ts_internet_select.test | LINK | 0.400318 | 1.422867 | 2.639143 | — | — | — |
| ts_io_context.test | LINK | 0.306715 | 1.038825 | 1.448509 | — | — | — |
| ts_io_context_select.test | LINK | 0.329668 | 1.095920 | 2.089414 | — | — | — |
| ts_net.test | LINK | 0.467158 | 1.653137 | 3.106512 | — | — | — |
| ts_net_select.test | LINK | 0.469613 | 1.680819 | 3.163764 | — | — | — |
| ts_netfwd.test | LINK | 0.455796 | 1.615105 | 3.162840 | — | — | — |
| ts_netfwd_select.test | LINK | 0.492736 | 1.634088 | 3.210044 | — | — | — |
| ts_socket.test | LINK | 0.402443 | 1.308223 | 2.455820 | — | — | — |
| ts_socket_select.test | LINK | 0.388438 | 1.344150 | 2.540131 | — | — | — |
| ts_timer.test | LINK | 0.335527 | 1.141288 | 2.035981 | — | — | — |
| ts_timer_select.test | LINK | 0.349049 | 1.169160 | 2.147684 | — | — | — |
| use_awaitable.test | LINK | 0.118293 | 0.412852 | 0.560090 | — | — | — |
| use_awaitable_select.test | LINK | 0.174947 | 0.393343 | 0.608117 | — | — | — |
| wait_traits.test | LINK | 0.193295 | 0.390603 | 0.556474 | — | — | — |
| wait_traits_select.test | LINK | 0.196221 | 0.397010 | 0.558705 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.187499 | 0.401498 | 0.551120 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.190545 | 0.387741 | 0.568825 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.192001 | 0.387553 | 0.549620 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.194596 | 0.398216 | 0.552265 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.185468 | 0.394950 | 0.566141 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.187270 | 0.376980 | 0.538829 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.194536 | 0.387105 | 0.560269 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.196945 | 0.398113 | 0.559487 | — | — | — |
| windows_object_handle.test | LINK | 0.510821 | 1.054551 | 1.485373 | — | — | — |
| windows_object_handle_select.test | LINK | 0.531521 | 1.123216 | 1.980793 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.533769 | 1.118669 | 1.699338 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.545053 | 1.217866 | 2.183768 | — | — | — |
| windows_random_access_handle.test | LINK | 0.512772 | 1.070460 | 1.557667 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.537446 | 1.122513 | 2.023558 | — | — | — |
| windows_stream_handle.test | LINK | 0.524084 | 1.045871 | 1.530572 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.527448 | 1.142289 | 2.030368 | — | — | — |
| writable_pipe.test | LINK | 0.877661 | 4.233273 | 4.385428 | — | — | — |
| writable_pipe_select.test | LINK | 0.914997 | 4.425395 | 4.754118 | — | — | — |
| write.test | RUN | 3.986360 | 21.518456 | 23.206269 | 0.003057 | 0.002856 | 0.002634 |
| write_select.test | RUN | 4.004535 | 21.703914 | 23.261722 | 0.003114 | 0.002875 | 0.002468 |
| write_at.test | RUN | 3.886589 | 29.961089 | 30.883098 | 0.003509 | 0.002982 | 0.003297 |
| write_at_select.test | RUN | 3.877668 | 30.320856 | 30.965245 | 0.003220 | 0.003327 | 0.003255 |
| any_executor.test | RUN | 1.393967 | 10.147681 | 9.497007 | 0.002758 | 0.002648 | 0.003122 |
| blocking.test | RUN | 2.987069 | 12.141713 | 19.805386 | 0.008788 | 0.008790 | 0.008846 |
| blocking_adaptation.test | RUN | 1.515891 | 5.372161 | 9.355650 | 0.004602 | 0.004730 | 0.004886 |
| context_as.test | RUN | 0.681065 | 3.890127 | 3.187467 | 0.002292 | 0.002366 | 0.002302 |
| executor.test | RUN | 0.197652 | 0.414129 | 0.615380 | 0.001960 | 0.002068 | 0.002116 |
| inline_exception_handling.test | RUN | 2.626752 | 11.497004 | 19.390711 | 0.005698 | 0.005656 | 0.005793 |
| invocable_archetype.test | RUN | 0.210445 | 0.407673 | 0.603221 | 0.002120 | 0.002114 | 0.002157 |
| mapping.test | RUN | 2.693452 | 11.694997 | 19.415643 | 0.006724 | 0.005976 | 0.005929 |
| outstanding_work.test | RUN | 1.364885 | 5.242402 | 9.109556 | 0.004653 | 0.004744 | 0.004775 |
| prefer_only.test | RUN | 0.451686 | 2.194079 | 2.059734 | 0.002163 | 0.002188 | 0.002144 |
| relationship.test | RUN | 0.993973 | 4.381050 | 7.835791 | 0.003087 | 0.003307 | 0.003219 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.017×, 0.999× | 1.004× |
| clang | 1.009× | 0.999×, 1.020× | 1.021× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 2 | 0.001977s | 0.002031s | 0.001950s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001935s | 0.002037s | 0.001971s | byte equality observed |
| any_completion_handler.test | 7 | 0.001523s | 0.001567s | 0.001501s | byte equality observed |
| any_completion_handler_select.test | 5 | 0.001518s | 0.001527s | 0.001505s | byte equality observed |
| any_io_executor.test | 5 | 0.001918s | 0.001951s | 0.001901s | byte equality observed |
| any_io_executor_select.test | 4 | 0.001970s | 0.001972s | 0.001942s | byte equality observed |
| append.test | 8 | 0.001461s | 0.001461s | 0.001431s | byte equality observed |
| append_select.test | 8 | 0.001419s | 0.001453s | 0.001427s | byte equality observed |
| as_tuple.test | 8 | 0.001551s | 0.001549s | 0.001517s | byte equality observed |
| as_tuple_select.test | 7 | 0.001459s | 0.001485s | 0.001475s | byte equality observed |
| bind_allocator.test | 1 | 0.001834s | 0.001828s | 0.001866s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001616s | 0.001653s | 0.001575s | byte equality observed |
| bind_cancellation_slot.test | 9 | 0.001309s | 0.001334s | 0.001336s | byte equality observed |
| bind_cancellation_slot_select.test | 9 | 0.001221s | 0.001213s | 0.001209s | byte equality observed |
| bind_executor.test | 1 | 0.001754s | 0.001742s | 0.001747s | byte equality observed |
| bind_executor_select.test | 1 | 0.001841s | 0.001911s | 0.002090s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001311s | 0.001342s | 0.001288s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001278s | 0.001329s | 0.001264s | byte equality observed |
| buffer.test | 10 | 0.001267s | 0.001285s | 0.001289s | byte equality observed |
| buffer_select.test | 10 | 0.001244s | 0.001297s | 0.001241s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001611s | 0.001571s | 0.001690s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001566s | 0.001573s | 0.001541s | byte equality observed |
| buffered_stream.test | 10 | 0.001594s | 0.001607s | 0.001652s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001588s | 0.001589s | 0.001578s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001622s | 0.001614s | 0.001626s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001564s | 0.001623s | 0.001609s | byte equality observed |
| buffers_iterator.test | 10 | 0.001244s | 0.001224s | 0.001221s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001219s | 0.001216s | 0.001214s | byte equality observed |
| cancel_after.test | 1 | 0.003000s | 0.003495s | 0.003615s | byte equality observed |
| cancel_after_select.test | 1 | 0.002651s | 0.002875s | 0.003053s | byte equality observed |
| cancel_at.test | 1 | 0.003111s | 0.003883s | 0.003809s | byte equality observed |
| cancel_at_select.test | 1 | 0.002913s | 0.003619s | 0.003644s | byte equality observed |
| co_composed.test | 10 | 0.001247s | 0.001229s | 0.001219s | byte equality observed |
| co_composed_select.test | 10 | 0.001246s | 0.001239s | 0.001257s | byte equality observed |
| compose.test | 1 | 0.001762s | 0.001982s | 0.001933s | byte equality observed |
| compose_select.test | 1 | 0.001477s | 0.001574s | 0.001564s | byte equality observed |
| composed.test | 1 | 0.001960s | 0.002170s | 0.002098s | byte equality observed |
| composed_select.test | 1 | 0.001570s | 0.001642s | 0.001722s | byte equality observed |
| config.test | 9 | 0.001332s | 0.001288s | 0.001311s | byte equality observed |
| config_select.test | 10 | 0.001299s | 0.001287s | 0.001293s | byte equality observed |
| connect_pipe.test | 10 | 0.001330s | 0.001315s | 0.001338s | byte equality observed |
| connect_pipe_select.test | 9 | 0.001364s | 0.001326s | 0.001340s | byte equality observed |
| consign.test | 10 | 0.001327s | 0.001341s | 0.001323s | byte equality observed |
| consign_select.test | 10 | 0.001293s | 0.001300s | 0.001268s | byte equality observed |
| deadline_timer.test | 1 | 0.002573s | 0.002716s | 0.002737s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002341s | 0.002388s | 0.002390s | byte equality observed |
| deferred.test | 10 | 0.001115s | 0.001140s | 0.001140s | byte equality observed |
| deferred_select.test | 10 | 0.001098s | 0.001084s | 0.001098s | byte equality observed |
| disposition.test | 10 | 0.001145s | 0.001146s | 0.001162s | byte equality observed |
| disposition_select.test | 10 | 0.001156s | 0.001139s | 0.001170s | byte equality observed |
| error.test | 10 | 0.001134s | 0.001124s | 0.001145s | byte equality observed |
| error_select.test | 10 | 0.001133s | 0.001151s | 0.001143s | byte equality observed |
| inline_executor.test | 10 | 0.001139s | 0.001155s | 0.001146s | byte equality observed |
| inline_executor_select.test | 10 | 0.001140s | 0.001150s | 0.001150s | byte equality observed |
| inline_or_executor.test | 10 | 0.001147s | 0.001171s | 0.001158s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001144s | 0.001170s | 0.001137s | byte equality observed |
| io_context.test | 1 | 0.002099s | 0.002157s | 0.002135s | byte equality observed |
| io_context_select.test | 1 | 0.002245s | 0.002368s | 0.002458s | byte equality observed |
| io_context_strand.test | 1 | 0.002416s | 0.002452s | 0.002438s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002043s | 0.002154s | 0.002177s | byte equality observed |
| ip_host_name.test | 10 | 0.001160s | 0.001162s | 0.001159s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001116s | 0.001121s | 0.001114s | byte equality observed |
| ip_icmp.test | 10 | 0.001158s | 0.001180s | 0.001130s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001150s | 0.001171s | 0.001144s | byte equality observed |
| ip_multicast.test | 10 | 0.001237s | 0.001264s | 0.001245s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001218s | 0.001233s | 0.001226s | byte equality observed |
| ip_tcp.test | 10 | 0.001731s | 0.001756s | 0.001768s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001648s | 0.001684s | 0.001686s | byte equality observed |
| ip_udp.test | 10 | 0.001271s | 0.001293s | 0.001275s | byte equality observed |
| ip_udp_select.test | 10 | 0.001246s | 0.001276s | 0.001252s | byte equality observed |
| ip_unicast.test | 10 | 0.001212s | 0.001337s | 0.001214s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001185s | 0.001366s | 0.001195s | byte equality observed |
| ip_v6_only.test | 10 | 0.001311s | 0.001331s | 0.001218s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001337s | 0.001303s | 0.001200s | byte equality observed |
| is_read_buffered.test | 10 | 0.001261s | 0.001245s | 0.001118s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001243s | 0.001252s | 0.001159s | byte equality observed |
| is_write_buffered.test | 10 | 0.001304s | 0.001223s | 0.001280s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001300s | 0.001245s | 0.001286s | byte equality observed |
| prepend.test | 10 | 0.001291s | 0.001341s | 0.001336s | byte equality observed |
| prepend_select.test | 10 | 0.001255s | 0.001302s | 0.001284s | byte equality observed |
| read.test | 10 | 0.001766s | 0.001763s | 0.001697s | byte equality observed |
| read_at.test | 9 | 0.002149s | 0.002287s | 0.002148s | byte equality observed |
| read_at_select.test | 9 | 0.002091s | 0.002230s | 0.002194s | byte equality observed |
| read_select.test | 10 | 0.001817s | 0.001731s | 0.001741s | byte equality observed |
| read_until.test | 10 | 0.001459s | 0.001434s | 0.001433s | byte equality observed |
| read_until_select.test | 10 | 0.001482s | 0.001419s | 0.001418s | byte equality observed |
| recycling_allocator.test | 10 | 0.001213s | 0.001195s | 0.001223s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001232s | 0.001197s | 0.001270s | byte equality observed |
| signal_set.test | 10 | 0.001304s | 0.001292s | 0.001284s | byte equality observed |
| signal_set_select.test | 10 | 0.001287s | 0.001277s | 0.001258s | byte equality observed |
| socket_base.test | 10 | 0.001353s | 0.001412s | 0.001406s | byte equality observed |
| socket_base_select.test | 10 | 0.001409s | 0.001393s | 0.001354s | byte equality observed |
| spawn.test | 10 | 0.001495s | 0.001484s | 0.001456s | byte equality observed |
| spawn_select.test | 10 | 0.001476s | 0.001466s | 0.001493s | byte equality observed |
| static_thread_pool.test | 10 | 0.001250s | 0.001274s | 0.001194s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001184s | 0.001176s | 0.001177s | byte equality observed |
| strand.test | 1 | 0.002321s | 0.002200s | 0.002347s | byte equality observed |
| strand_select.test | 1 | 0.001866s | 0.001949s | 0.001890s | byte equality observed |
| streambuf.test | 10 | 0.001223s | 0.001233s | 0.001268s | byte equality observed |
| streambuf_select.test | 10 | 0.001249s | 0.001268s | 0.001235s | byte equality observed |
| thread_pool.test | 8 | 0.002874s | 0.002956s | 0.002942s | byte equality observed |
| thread_pool_select.test | 8 | 0.002852s | 0.002883s | 0.002867s | byte equality observed |
| write.test | 10 | 0.001869s | 0.001765s | 0.001799s | byte equality observed |
| write_at.test | 10 | 0.002031s | 0.001985s | 0.001894s | byte equality observed |
| write_at_select.test | 10 | 0.001942s | 0.001938s | 0.001901s | byte equality observed |
| write_select.test | 10 | 0.001857s | 0.001756s | 0.001786s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
