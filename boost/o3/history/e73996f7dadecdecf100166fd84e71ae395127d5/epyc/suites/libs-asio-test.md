# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.640662 | 3.715262 | 3.593623 | 0.002584 | 0.002792 | 0.002401 |
| any_completion_executor_select.test | RUN | 0.660707 | 3.839500 | 3.728536 | 0.002445 | 0.002834 | 0.002488 |
| any_completion_handler.test | RUN | 0.778336 | 3.458928 | 3.331864 | 0.001957 | 0.001895 | 0.002098 |
| any_completion_handler_select.test | RUN | 0.756059 | 3.538204 | 3.540875 | 0.001927 | 0.002026 | 0.002042 |
| any_io_executor.test | RUN | 0.699203 | 4.058336 | 3.820160 | 0.002260 | 0.002438 | 0.002496 |
| any_io_executor_select.test | RUN | 0.717145 | 4.009115 | 4.110366 | 0.002214 | 0.002654 | 0.002544 |
| append.test | RUN | 0.637151 | 3.227213 | 2.966347 | 0.001896 | 0.002086 | 0.001783 |
| append_select.test | RUN | 0.624764 | 3.230739 | 2.866206 | 0.001904 | 0.001910 | 0.001707 |
| as_tuple.test | RUN | 0.812189 | 3.887839 | 4.123960 | 0.002028 | 0.002091 | 0.002076 |
| as_tuple_select.test | RUN | 0.827604 | 3.869117 | 4.071850 | 0.001722 | 0.001486 | 0.001784 |
| associated_allocator.test | LINK | 0.187415 | 0.351556 | 0.447851 | — | — | — |
| associated_allocator_select.test | LINK | 0.175727 | 0.349321 | 0.488433 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.197368 | 0.378091 | 0.512978 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.203253 | 0.389848 | 0.536054 | — | — | — |
| associated_executor.test | LINK | 0.293654 | 0.667668 | 0.837678 | — | — | — |
| associated_executor_select.test | LINK | 0.294795 | 0.652149 | 0.803480 | — | — | — |
| associated_immediate_executor.test | LINK | 0.264859 | 0.612602 | 0.770235 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.253602 | 0.589566 | 0.712525 | — | — | — |
| associator.test | LINK | 0.149213 | 0.289412 | 0.364019 | — | — | — |
| associator_select.test | LINK | 0.146290 | 0.289218 | 0.396907 | — | — | — |
| awaitable.test | LINK | 0.148582 | 0.298904 | 0.381727 | — | — | — |
| awaitable_select.test | LINK | 0.144345 | 0.280869 | 0.362880 | — | — | — |
| basic_datagram_socket.test | LINK | 0.438476 | 0.929370 | 1.435930 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.439703 | 0.954258 | 1.464146 | — | — | — |
| basic_deadline_timer.test | LINK | 0.529288 | 1.060260 | 1.690605 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.525519 | 1.034848 | 1.713573 | — | — | — |
| basic_file.test | LINK | 0.149677 | 0.291345 | 0.379096 | — | — | — |
| basic_file_select.test | LINK | 0.150159 | 0.283345 | 0.383888 | — | — | — |
| basic_random_access_file.test | LINK | 0.146764 | 0.279810 | 0.390625 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.145693 | 0.276159 | 0.391590 | — | — | — |
| basic_raw_socket.test | LINK | 0.433376 | 0.839037 | 1.465299 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.441588 | 0.875781 | 1.490831 | — | — | — |
| basic_readable_pipe.test | LINK | 0.424843 | 0.864137 | 1.256938 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.439252 | 0.908792 | 1.510674 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.428125 | 0.902242 | 1.474060 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.446178 | 0.930080 | 1.494334 | — | — | — |
| basic_signal_set.test | LINK | 0.409838 | 0.818083 | 1.143572 | — | — | — |
| basic_signal_set_select.test | LINK | 0.419070 | 0.882525 | 1.427151 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.432295 | 0.903254 | 1.437701 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.448005 | 0.926531 | 1.457744 | — | — | — |
| basic_stream_file.test | LINK | 0.144895 | 0.296250 | 0.399448 | — | — | — |
| basic_stream_file_select.test | LINK | 0.147829 | 0.298808 | 0.399888 | — | — | — |
| basic_stream_socket.test | LINK | 0.433586 | 0.897924 | 1.443590 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.439349 | 0.917832 | 1.484262 | — | — | — |
| basic_streambuf.test | LINK | 0.222753 | 0.421149 | 0.575298 | — | — | — |
| basic_streambuf_select.test | LINK | 0.227895 | 0.429052 | 0.587158 | — | — | — |
| basic_waitable_timer.test | LINK | 0.407208 | 0.859336 | 1.355499 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.418101 | 0.891892 | 1.387579 | — | — | — |
| basic_writable_pipe.test | LINK | 0.420302 | 0.866473 | 1.273725 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.434517 | 0.927451 | 1.539968 | — | — | — |
| bind_allocator.test | RUN | 0.688876 | 3.272370 | 3.213109 | 0.002156 | 0.002205 | 0.002213 |
| bind_allocator_select.test | RUN | 0.700719 | 3.307346 | 3.190018 | 0.002162 | 0.001768 | 0.002092 |
| bind_cancellation_slot.test | RUN | 0.695425 | 3.305658 | 3.264969 | 0.001404 | 0.001608 | 0.001519 |
| bind_cancellation_slot_select.test | RUN | 0.713057 | 3.306713 | 3.082323 | 0.001312 | 0.001548 | 0.001437 |
| bind_executor.test | RUN | 0.461199 | 2.285739 | 1.966833 | 0.002251 | 0.002126 | 0.002077 |
| bind_executor_select.test | RUN | 0.464709 | 2.323538 | 1.975211 | 0.001628 | 0.002065 | 0.001876 |
| bind_immediate_executor.test | RUN | 0.352809 | 1.892870 | 1.239750 | 0.001518 | 0.001460 | 0.001390 |
| bind_immediate_executor_select.test | RUN | 0.365864 | 1.864404 | 1.373998 | 0.001474 | 0.001479 | 0.001381 |
| buffer.test | RUN | 0.225057 | 0.797462 | 0.770411 | 0.001425 | 0.001312 | 0.001336 |
| buffer_select.test | RUN | 0.224903 | 0.800072 | 0.772479 | 0.001350 | 0.001456 | 0.001375 |
| buffer_registration.test | LINK | 0.177506 | 0.411558 | 0.467042 | — | — | — |
| buffer_registration_select.test | LINK | 0.180438 | 0.406633 | 0.455885 | — | — | — |
| buffered_read_stream.test | RUN | 0.740489 | 5.089472 | 4.802339 | 0.001808 | 0.002013 | 0.002078 |
| buffered_read_stream_select.test | RUN | 0.742814 | 5.137687 | 4.568490 | 0.001860 | 0.002168 | 0.002354 |
| buffered_stream.test | RUN | 1.111614 | 7.840613 | 7.894955 | 0.002158 | 0.002462 | 0.002368 |
| buffered_stream_select.test | RUN | 1.207370 | 7.893019 | 7.640602 | 0.002470 | 0.002351 | 0.002376 |
| buffered_write_stream.test | RUN | 1.218674 | 6.785998 | 6.760681 | 0.002186 | 0.002512 | 0.002362 |
| buffered_write_stream_select.test | RUN | 1.263381 | 6.905346 | 6.474417 | 0.002102 | 0.002424 | 0.002338 |
| buffers_iterator.test | RUN | 0.293893 | 0.658389 | 1.093466 | 0.001806 | 0.001792 | 0.001698 |
| buffers_iterator_select.test | RUN | 0.280020 | 0.662182 | 1.080716 | 0.001524 | 0.001646 | 0.001738 |
| cancel_after.test | RUN | 1.003531 | 5.282674 | 4.948101 | 0.004192 | 0.004202 | 0.003784 |
| cancel_after_select.test | RUN | 1.004535 | 5.316084 | 4.929975 | 0.003531 | 0.003730 | 0.003793 |
| cancel_at.test | RUN | 1.006633 | 4.666004 | 4.683062 | 0.003057 | 0.003664 | 0.003659 |
| cancel_at_select.test | RUN | 1.015549 | 4.627086 | 4.656096 | 0.003485 | 0.003434 | 0.003463 |
| cancellation_signal.test | LINK | 0.123409 | 0.243969 | 0.294286 | — | — | — |
| cancellation_signal_select.test | LINK | 0.185209 | 0.247470 | 0.303998 | — | — | — |
| cancellation_state.test | LINK | 0.183373 | 0.248094 | 0.315962 | — | — | — |
| cancellation_state_select.test | LINK | 0.184400 | 0.253733 | 0.446343 | — | — | — |
| cancellation_type.test | LINK | 0.144005 | 0.193719 | 0.391184 | — | — | — |
| cancellation_type_select.test | LINK | 0.144752 | 0.190713 | 0.395947 | — | — | — |
| co_composed.test | RUN | 0.144832 | 0.194741 | 0.369241 | 0.001592 | 0.001450 | 0.001524 |
| co_composed_select.test | RUN | 0.145367 | 0.198066 | 0.381957 | 0.001553 | 0.001692 | 0.001458 |
| co_spawn.test | LINK | 0.145785 | 0.257704 | 0.376147 | — | — | — |
| co_spawn_select.test | LINK | 0.143667 | 0.277698 | 0.386120 | — | — | — |
| completion_condition.test | LINK | 0.190872 | 0.437439 | 0.504317 | — | — | — |
| completion_condition_select.test | LINK | 0.190284 | 0.423883 | 0.529946 | — | — | — |
| compose.test | RUN | 0.821870 | 4.109124 | 4.087733 | 0.002484 | 0.002326 | 0.002254 |
| compose_select.test | RUN | 0.830740 | 4.082089 | 3.990919 | 0.002400 | 0.002154 | 0.002246 |
| composed.test | RUN | 0.771119 | 4.081032 | 3.971201 | 0.001842 | 0.002074 | 0.001988 |
| composed_select.test | RUN | 0.818251 | 3.991030 | 3.890759 | 0.001992 | 0.001886 | 0.001824 |
| config.test | RUN | 0.379196 | 2.568331 | 1.850545 | 0.001866 | 0.001958 | 0.001762 |
| config_select.test | RUN | 0.491595 | 2.747966 | 1.973516 | 0.001932 | 0.001893 | 0.001888 |
| connect.test | LINK | 1.309614 | 8.638903 | 8.380181 | — | — | — |
| connect_select.test | LINK | 1.317796 | 8.547506 | 8.475966 | — | — | — |
| connect_pipe.test | RUN | 0.698321 | 3.286407 | 3.104545 | 0.001990 | 0.002010 | 0.001873 |
| connect_pipe_select.test | RUN | 0.730561 | 3.370023 | 3.341123 | 0.001962 | 0.001946 | 0.001936 |
| consign.test | RUN | 0.616987 | 3.190308 | 2.767008 | 0.001985 | 0.001801 | 0.001853 |
| consign_select.test | RUN | 0.628885 | 3.216177 | 2.780590 | 0.001894 | 0.001820 | 0.001881 |
| coroutine.test | LINK | 0.148806 | 0.338208 | 0.389119 | — | — | — |
| coroutine_select.test | LINK | 0.146906 | 0.335514 | 0.433577 | — | — | — |
| deadline_timer.test | RUN | 0.893873 | 4.117091 | 4.131903 | 0.003118 | 0.003364 | 0.003560 |
| deadline_timer_select.test | RUN | 0.915363 | 4.156356 | 4.136001 | 0.003196 | 0.003256 | 0.003523 |
| deferred.test | RUN | 0.156259 | 0.305221 | 0.433783 | 0.001885 | 0.001771 | 0.001868 |
| deferred_select.test | RUN | 0.162235 | 0.316664 | 0.419588 | 0.001818 | 0.001968 | 0.001766 |
| detached.test | LINK | 0.187124 | 0.352599 | 0.441344 | — | — | — |
| detached_select.test | LINK | 0.182762 | 0.361292 | 0.470603 | — | — | — |
| disposition.test | RUN | 0.195946 | 0.817567 | 0.812687 | 0.001485 | 0.001966 | 0.001860 |
| disposition_select.test | RUN | 0.166917 | 0.805380 | 0.812140 | 0.001450 | 0.001952 | 0.001813 |
| error.test | RUN | 0.156986 | 0.791249 | 0.729715 | 0.001433 | 0.001888 | 0.001742 |
| error_select.test | RUN | 0.155906 | 0.772754 | 0.749794 | 0.001481 | 0.001887 | 0.001810 |
| file_base.test | LINK | 0.195144 | 0.630471 | 0.759581 | — | — | — |
| file_base_select.test | LINK | 0.197161 | 0.631280 | 0.684869 | — | — | — |
| fwd_first.test | LINK | 0.438461 | 0.954152 | 1.440048 | — | — | — |
| fwd_last.test | LINK | 0.441969 | 0.925745 | 1.422629 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.175340 | 0.388106 | 0.511951 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.211745 | 0.392670 | 0.507603 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.663539 | 3.337380 | 2.838714 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.638230 | 3.393378 | 2.799343 | — | — | — |
| generic_raw_protocol.test | LINK | 0.637279 | 3.319955 | 2.784996 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.632565 | 3.418505 | 2.763538 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.570362 | 2.834604 | 2.407519 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.571936 | 2.856539 | 2.363015 | — | — | — |
| generic_stream_protocol.test | LINK | 0.600699 | 3.001550 | 2.590437 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.598449 | 3.040765 | 2.574704 | — | — | — |
| high_resolution_timer.test | LINK | 0.279578 | 0.585664 | 0.803108 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.288335 | 0.587346 | 0.807637 | — | — | — |
| immediate.test | LINK | 0.205185 | 0.441566 | 0.502382 | — | — | — |
| immediate_select.test | LINK | 0.201633 | 0.432777 | 0.497920 | — | — | — |
| inline_executor.test | RUN | 0.244983 | 0.669925 | 0.746602 | 0.001500 | 0.001462 | 0.001409 |
| inline_executor_select.test | RUN | 0.245245 | 0.677393 | 0.743176 | 0.001459 | 0.001373 | 0.001242 |
| inline_or_executor.test | RUN | 0.374198 | 1.947073 | 1.417888 | 0.001526 | 0.001458 | 0.001419 |
| inline_or_executor_select.test | RUN | 0.386099 | 2.003858 | 1.561805 | 0.001480 | 0.001494 | 0.001391 |
| io_context.test | RUN | 0.530306 | 2.956247 | 2.514519 | 0.002536 | 0.002425 | 0.002410 |
| io_context_select.test | RUN | 0.536830 | 2.906774 | 2.505814 | 0.002318 | 0.002130 | 0.002333 |
| io_context_strand.test | RUN | 0.490450 | 2.534267 | 2.165703 | 0.002341 | 0.002267 | 0.002432 |
| io_context_strand_select.test | RUN | 0.515190 | 2.502192 | 2.199295 | 0.002216 | 0.002184 | 0.002071 |
| ip_address.test | LINK | 0.194213 | 0.592033 | 0.632019 | — | — | — |
| ip_address_select.test | LINK | 0.200597 | 0.595053 | 0.629564 | — | — | — |
| ip_address_v4.test | LINK | 0.203520 | 0.620740 | 0.684598 | — | — | — |
| ip_address_v4_select.test | LINK | 0.204353 | 0.625749 | 0.681451 | — | — | — |
| ip_address_v6.test | LINK | 0.228781 | 0.816204 | 0.857325 | — | — | — |
| ip_address_v6_select.test | LINK | 0.227059 | 0.814901 | 0.836485 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.180058 | 0.404825 | 0.554542 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.177530 | 0.401912 | 0.542197 | — | — | — |
| ip_basic_resolver.test | LINK | 0.288338 | 0.583913 | 0.821141 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.294179 | 0.599731 | 0.865700 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.101867 | 0.195138 | 0.328882 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.100975 | 0.195323 | 0.394897 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.180322 | 0.420698 | 0.897452 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.180528 | 0.396223 | 0.889670 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.173055 | 0.381388 | 0.871057 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.171801 | 0.382687 | 0.868121 | — | — | — |
| ip_host_name.test | RUN | 0.184752 | 0.495796 | 0.957514 | 0.001462 | 0.001403 | 0.001726 |
| ip_host_name_select.test | RUN | 0.182061 | 0.497789 | 0.966946 | 0.001402 | 0.001442 | 0.001706 |
| ip_icmp.test | RUN | 0.777617 | 6.594563 | 5.940035 | 0.001532 | 0.001932 | 0.001434 |
| ip_icmp_select.test | RUN | 0.776343 | 6.810349 | 5.756299 | 0.001490 | 0.002041 | 0.001535 |
| ip_multicast.test | RUN | 0.469325 | 3.471042 | 3.385119 | 0.001638 | 0.001999 | 0.002064 |
| ip_multicast_select.test | RUN | 0.482875 | 3.435863 | 3.383637 | 0.001596 | 0.001980 | 0.001734 |
| ip_resolver_query_base.test | LINK | 0.117537 | 0.303796 | 0.403794 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.117880 | 0.305928 | 0.404922 | — | — | — |
| ip_tcp.test | RUN | 1.098445 | 9.930677 | 9.177947 | 0.002050 | 0.002742 | 0.002602 |
| ip_tcp_select.test | RUN | 1.111032 | 10.399483 | 8.963620 | 0.002024 | 0.002812 | 0.002356 |
| ip_udp.test | RUN | 0.825090 | 7.124190 | 6.301065 | 0.001646 | 0.002120 | 0.001975 |
| ip_udp_select.test | RUN | 0.819726 | 7.255262 | 6.134185 | 0.001618 | 0.002024 | 0.001907 |
| ip_unicast.test | RUN | 0.443353 | 3.126001 | 2.933962 | 0.001600 | 0.002024 | 0.001547 |
| ip_unicast_select.test | RUN | 0.459727 | 3.188332 | 2.918565 | 0.001600 | 0.001852 | 0.001942 |
| ip_v6_only.test | RUN | 0.452866 | 3.226470 | 3.117240 | 0.001584 | 0.002144 | 0.001589 |
| ip_v6_only_select.test | RUN | 0.473774 | 3.385677 | 3.108950 | 0.001613 | 0.002032 | 0.001650 |
| is_read_buffered.test | RUN | 0.332031 | 1.009860 | 1.710194 | 0.001421 | 0.001830 | 0.001770 |
| is_read_buffered_select.test | RUN | 0.333774 | 1.032875 | 1.760240 | 0.001454 | 0.001756 | 0.001458 |
| is_write_buffered.test | RUN | 0.325788 | 1.009938 | 1.712237 | 0.001410 | 0.001767 | 0.001590 |
| is_write_buffered_select.test | RUN | 0.335127 | 1.037968 | 1.736726 | 0.001486 | 0.001582 | 0.001788 |
| local_basic_endpoint.test | LINK | 0.172229 | 0.580030 | 0.895738 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.168380 | 0.553481 | 0.897075 | — | — | — |
| local_connect_pair.test | LINK | 0.424611 | 3.189491 | 2.877179 | — | — | — |
| local_connect_pair_select.test | LINK | 0.426165 | 3.166285 | 2.857431 | — | — | — |
| local_datagram_protocol.test | LINK | 0.658690 | 4.128793 | 3.971336 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.814496 | 4.168580 | 3.882084 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.829237 | 4.066035 | 3.928862 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.814769 | 4.116324 | 3.899912 | — | — | — |
| local_stream_protocol.test | LINK | 0.777831 | 3.883807 | 3.745420 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.789361 | 3.877161 | 3.684934 | — | — | — |
| placeholders.test | LINK | 0.159237 | 0.317257 | 0.426288 | — | — | — |
| placeholders_select.test | LINK | 0.162837 | 0.299517 | 0.426708 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.417068 | 0.818768 | 1.269933 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.435525 | 0.931943 | 1.533319 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.427639 | 0.849061 | 1.307639 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.439095 | 0.901115 | 1.563686 | — | — | — |
| posix_descriptor_base.test | LINK | 0.176554 | 0.341706 | 0.385512 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.174305 | 0.341422 | 0.391438 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.771076 | 3.933742 | 3.647396 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.779598 | 4.048503 | 3.788231 | — | — | — |
| prepend.test | RUN | 0.633361 | 3.175675 | 2.954924 | 0.001670 | 0.001864 | 0.001861 |
| prepend_select.test | RUN | 0.641116 | 3.221586 | 2.940316 | 0.001854 | 0.001882 | 0.001792 |
| random_access_file.test | LINK | 0.379637 | 0.776923 | 0.974759 | — | — | — |
| random_access_file_select.test | LINK | 0.401518 | 0.820683 | 1.326321 | — | — | — |
| read.test | RUN | 2.073413 | 19.931670 | 17.228617 | 0.002566 | 0.002426 | 0.002432 |
| read_select.test | RUN | 2.071793 | 19.868378 | 17.255173 | 0.002598 | 0.002554 | 0.002516 |
| read_at.test | RUN | 2.033557 | 29.055928 | 23.368474 | 0.003102 | 0.002721 | 0.002832 |
| read_at_select.test | RUN | 2.040462 | 28.886810 | 23.800704 | 0.003099 | 0.002902 | 0.002871 |
| read_until.test | RUN | 1.065752 | 7.487594 | 6.029454 | 0.002060 | 0.002176 | 0.001923 |
| read_until_select.test | RUN | 1.086685 | 7.604884 | 6.158067 | 0.001956 | 0.002268 | 0.002124 |
| readable_pipe.test | LINK | 0.665945 | 3.188246 | 2.944585 | — | — | — |
| readable_pipe_select.test | LINK | 0.674202 | 3.306913 | 3.167330 | — | — | — |
| recycling_allocator.test | RUN | 0.207699 | 0.487288 | 0.629777 | 0.001798 | 0.001758 | 0.001848 |
| recycling_allocator_select.test | RUN | 0.212002 | 0.488992 | 0.642816 | 0.001778 | 0.001250 | 0.001944 |
| redirect_disposition.test | LINK | 0.856546 | 4.546442 | 4.577182 | — | — | — |
| redirect_disposition_select.test | LINK | 0.851734 | 4.511107 | 4.497510 | — | — | — |
| redirect_error.test | LINK | 0.778388 | 3.771996 | 3.928074 | — | — | — |
| redirect_error_select.test | LINK | 0.783447 | 3.766157 | 3.904633 | — | — | — |
| registered_buffer.test | LINK | 0.208014 | 0.399987 | 0.562509 | — | — | — |
| registered_buffer_select.test | LINK | 0.207623 | 0.388292 | 0.578126 | — | — | — |
| signal_set.test | RUN | 0.656389 | 3.151482 | 2.696334 | 0.001946 | 0.001920 | 0.001772 |
| signal_set_select.test | RUN | 0.684400 | 3.273116 | 3.040355 | 0.001898 | 0.001903 | 0.001845 |
| signal_set_base.test | LINK | 0.194860 | 0.325975 | 0.416958 | — | — | — |
| signal_set_base_select.test | LINK | 0.188877 | 0.327668 | 0.420504 | — | — | — |
| socket_base.test | RUN | 0.776764 | 4.923299 | 4.171414 | 0.001996 | 0.002176 | 0.001851 |
| socket_base_select.test | RUN | 0.790204 | 4.680263 | 4.170132 | 0.001865 | 0.002182 | 0.001772 |
| spawn.test | RUN | 1.309937 | 7.616580 | 7.110569 | 0.001877 | 0.002282 | 0.002044 |
| spawn_select.test | RUN | 1.312562 | 7.525542 | 7.077802 | 0.002042 | 0.002213 | 0.002227 |
| static_thread_pool.test | RUN | 0.387807 | 0.754483 | 0.995120 | 0.001764 | 0.001923 | 0.001788 |
| static_thread_pool_select.test | RUN | 0.393561 | 0.805538 | 1.268511 | 0.001518 | 0.001879 | 0.001850 |
| steady_timer.test | LINK | 0.422906 | 0.874391 | 1.350834 | — | — | — |
| steady_timer_select.test | LINK | 0.414830 | 0.890708 | 1.395868 | — | — | — |
| strand.test | RUN | 0.813562 | 4.265779 | 4.263480 | 0.002637 | 0.002910 | 0.002835 |
| strand_select.test | RUN | 0.838807 | 4.227655 | 4.253616 | 0.002592 | 0.002656 | 0.002636 |
| stream_file.test | LINK | 0.397785 | 0.761078 | 1.027406 | — | — | — |
| stream_file_select.test | LINK | 0.411207 | 0.829856 | 1.309055 | — | — | — |
| streambuf.test | RUN | 0.171990 | 0.549525 | 0.696769 | 0.001637 | 0.001429 | 0.001713 |
| streambuf_select.test | RUN | 0.166870 | 0.436396 | 0.701744 | 0.001278 | 0.001476 | 0.001683 |
| system_timer.test | LINK | 0.542998 | 2.797442 | 2.582931 | — | — | — |
| system_timer_select.test | LINK | 0.546821 | 2.784708 | 2.367744 | — | — | — |
| system_context.test | LINK | 0.283878 | 0.506640 | 0.602784 | — | — | — |
| system_context_select.test | LINK | 0.290142 | 0.555358 | 0.744047 | — | — | — |
| system_executor.test | LINK | 0.329407 | 1.611865 | 1.125056 | — | — | — |
| system_executor_select.test | LINK | 0.338231 | 1.585417 | 1.255805 | — | — | — |
| this_coro.test | LINK | 0.101734 | 0.192345 | 0.228571 | — | — | — |
| this_coro_select.test | LINK | 0.101691 | 0.192662 | 0.231598 | — | — | — |
| thread_pool.test | RUN | 0.386627 | 2.134886 | 1.457273 | 0.002698 | 0.002970 | 0.002497 |
| thread_pool_select.test | RUN | 0.395576 | 2.217356 | 1.585027 | 0.002488 | 0.003081 | 0.002562 |
| time_traits.test | LINK | 0.222508 | 0.595263 | 0.470359 | — | — | — |
| time_traits_select.test | LINK | 0.221070 | 0.595615 | 0.473893 | — | — | — |
| ts_buffer.test | LINK | 0.212524 | 0.654386 | 0.511350 | — | — | — |
| ts_buffer_select.test | LINK | 0.213477 | 0.659554 | 0.503069 | — | — | — |
| ts_executor.test | LINK | 0.293932 | 0.927584 | 1.047610 | — | — | — |
| ts_executor_select.test | LINK | 0.304045 | 0.965603 | 1.613362 | — | — | — |
| ts_internet.test | LINK | 0.328741 | 1.035272 | 1.643001 | — | — | — |
| ts_internet_select.test | LINK | 0.329051 | 1.033615 | 1.644768 | — | — | — |
| ts_io_context.test | LINK | 0.359831 | 0.767603 | 1.002373 | — | — | — |
| ts_io_context_select.test | LINK | 0.373199 | 0.831665 | 1.251598 | — | — | — |
| ts_net.test | LINK | 0.407256 | 1.197097 | 1.998467 | — | — | — |
| ts_net_select.test | LINK | 0.414529 | 1.237571 | 2.072589 | — | — | — |
| ts_netfwd.test | LINK | 0.377739 | 1.210842 | 2.017682 | — | — | — |
| ts_netfwd_select.test | LINK | 0.384480 | 1.259200 | 2.059954 | — | — | — |
| ts_socket.test | LINK | 0.317184 | 0.951849 | 1.540511 | — | — | — |
| ts_socket_select.test | LINK | 0.322953 | 0.982909 | 1.589841 | — | — | — |
| ts_timer.test | LINK | 0.277695 | 0.836929 | 1.338045 | — | — | — |
| ts_timer_select.test | LINK | 0.282325 | 0.874625 | 1.351742 | — | — | — |
| use_awaitable.test | LINK | 0.102221 | 0.292900 | 0.352676 | — | — | — |
| use_awaitable_select.test | LINK | 0.100160 | 0.286578 | 0.355405 | — | — | — |
| wait_traits.test | LINK | 0.100273 | 0.279197 | 0.399182 | — | — | — |
| wait_traits_select.test | LINK | 0.102831 | 0.281310 | 0.354557 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.106374 | 0.282620 | 0.350672 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.103567 | 0.292715 | 0.363907 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.101335 | 0.292303 | 0.352020 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.099536 | 0.282614 | 0.364983 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.115753 | 0.293009 | 0.365906 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.125258 | 0.283253 | 0.358409 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.129474 | 0.283097 | 0.373003 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.147991 | 0.282057 | 0.375267 | — | — | — |
| windows_object_handle.test | LINK | 0.390753 | 0.701928 | 0.988081 | — | — | — |
| windows_object_handle_select.test | LINK | 0.418361 | 0.821999 | 1.259678 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.406534 | 0.831117 | 1.092214 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.425517 | 0.846646 | 1.335837 | — | — | — |
| windows_random_access_handle.test | LINK | 0.399708 | 0.783274 | 1.017020 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.415294 | 0.841254 | 1.259376 | — | — | — |
| windows_stream_handle.test | LINK | 0.389365 | 0.763357 | 0.983467 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.403799 | 0.847898 | 1.260045 | — | — | — |
| writable_pipe.test | LINK | 0.680303 | 3.201792 | 2.999506 | — | — | — |
| writable_pipe_select.test | LINK | 0.686977 | 3.359118 | 3.161942 | — | — | — |
| write.test | RUN | 2.046357 | 16.434820 | 16.439837 | 0.002626 | 0.002568 | 0.002479 |
| write_select.test | RUN | 2.049827 | 16.464772 | 16.620108 | 0.002515 | 0.002166 | 0.002594 |
| write_at.test | RUN | 2.069989 | 23.286405 | 21.248049 | 0.002718 | 0.002626 | 0.002631 |
| write_at_select.test | RUN | 2.087722 | 23.472607 | 21.245125 | 0.002566 | 0.002397 | 0.002586 |
| any_executor.test | RUN | 0.824795 | 7.721143 | 6.302399 | 0.002548 | 0.002432 | 0.002373 |
| blocking.test | RUN | 1.974646 | 9.445707 | 13.443969 | 0.007579 | 0.007386 | 0.007451 |
| blocking_adaptation.test | RUN | 1.015236 | 4.045383 | 6.225270 | 0.004158 | 0.004289 | 0.004116 |
| context_as.test | RUN | 0.524237 | 2.863544 | 2.081630 | 0.001978 | 0.002134 | 0.001870 |
| executor.test | RUN | 0.150063 | 0.282446 | 0.401941 | 0.001952 | 0.001674 | 0.001746 |
| inline_exception_handling.test | RUN | 1.923470 | 9.060449 | 13.298003 | 0.005088 | 0.005107 | 0.004996 |
| invocable_archetype.test | RUN | 0.163823 | 0.288993 | 0.397153 | 0.001839 | 0.001886 | 0.001800 |
| mapping.test | RUN | 1.875923 | 8.821660 | 13.232748 | 0.005370 | 0.005212 | 0.005207 |
| outstanding_work.test | RUN | 0.942164 | 3.820090 | 6.055242 | 0.004084 | 0.003847 | 0.004127 |
| prefer_only.test | RUN | 0.305735 | 1.567970 | 1.360541 | 0.001878 | 0.001844 | 0.001770 |
| relationship.test | RUN | 0.792598 | 3.853012 | 4.957413 | 0.003044 | 0.004074 | 0.004001 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.992×, 1.001× | 1.009× |
| clang | 1.003× | 1.005×, 1.001× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 4 | 0.001567s | 0.001594s | 0.001585s | byte equality observed |
| any_completion_executor_select.test | 5 | 0.001542s | 0.001569s | 0.001565s | byte equality observed |
| any_completion_handler.test | 6 | 0.001247s | 0.001247s | 0.001219s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001250s | 0.001240s | 0.001244s | byte equality observed |
| any_io_executor.test | 3 | 0.001560s | 0.001583s | 0.001600s | byte equality observed |
| any_io_executor_select.test | 6 | 0.001553s | 0.001587s | 0.001564s | byte equality observed |
| append.test | 10 | 0.001182s | 0.001187s | 0.001194s | byte equality observed |
| append_select.test | 9 | 0.001167s | 0.001134s | 0.001160s | byte equality observed |
| as_tuple.test | 7 | 0.001269s | 0.001267s | 0.001279s | byte equality observed |
| as_tuple_select.test | 8 | 0.001193s | 0.001200s | 0.001208s | byte equality observed |
| bind_allocator.test | 1 | 0.001681s | 0.001671s | 0.001644s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001455s | 0.001409s | 0.001417s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001133s | 0.001109s | 0.001122s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001049s | 0.001027s | 0.001044s | byte equality observed |
| bind_executor.test | 1 | 0.001636s | 0.001642s | 0.001667s | byte equality observed |
| bind_executor_select.test | 1 | 0.001959s | 0.001970s | 0.001960s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001051s | 0.001053s | 0.001079s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001035s | 0.001013s | 0.001029s | byte equality observed |
| buffer.test | 10 | 0.001009s | 0.000991s | 0.001007s | byte equality observed |
| buffer_select.test | 10 | 0.001001s | 0.000997s | 0.001006s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001333s | 0.001324s | 0.001318s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001276s | 0.001277s | 0.001314s | byte equality observed |
| buffered_stream.test | 10 | 0.001308s | 0.001299s | 0.001297s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001273s | 0.001289s | 0.001281s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001309s | 0.001292s | 0.001306s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001296s | 0.001300s | 0.001302s | byte equality observed |
| buffers_iterator.test | 10 | 0.001000s | 0.000985s | 0.001001s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000943s | 0.000966s | 0.000973s | byte equality observed |
| cancel_after.test | 1 | 0.003281s | 0.003235s | 0.003474s | byte equality observed |
| cancel_after_select.test | 1 | 0.002876s | 0.002701s | 0.002894s | byte equality observed |
| cancel_at.test | 1 | 0.003546s | 0.003734s | 0.003568s | byte equality observed |
| cancel_at_select.test | 1 | 0.003559s | 0.003457s | 0.003453s | byte equality observed |
| co_composed.test | 10 | 0.000997s | 0.000998s | 0.001026s | byte equality observed |
| co_composed_select.test | 10 | 0.000948s | 0.000950s | 0.000975s | byte equality observed |
| compose.test | 1 | 0.001640s | 0.001651s | 0.001697s | byte equality observed |
| compose_select.test | 1 | 0.001436s | 0.001557s | 0.001468s | byte equality observed |
| composed.test | 1 | 0.002011s | 0.001992s | 0.002052s | byte equality observed |
| composed_select.test | 1 | 0.001553s | 0.001518s | 0.001622s | byte equality observed |
| config.test | 10 | 0.001068s | 0.001064s | 0.001086s | byte equality observed |
| config_select.test | 10 | 0.001010s | 0.001060s | 0.001065s | byte equality observed |
| connect_pipe.test | 10 | 0.001077s | 0.001074s | 0.001097s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001059s | 0.001065s | 0.001048s | byte equality observed |
| consign.test | 10 | 0.001050s | 0.001059s | 0.001091s | byte equality observed |
| consign_select.test | 10 | 0.001031s | 0.001040s | 0.001016s | byte equality observed |
| deadline_timer.test | 1 | 0.002310s | 0.002341s | 0.002337s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002095s | 0.002065s | 0.002099s | byte equality observed |
| deferred.test | 10 | 0.000984s | 0.000969s | 0.000980s | byte equality observed |
| deferred_select.test | 10 | 0.000926s | 0.000913s | 0.000921s | byte equality observed |
| disposition.test | 10 | 0.000975s | 0.000986s | 0.000978s | byte equality observed |
| disposition_select.test | 10 | 0.000982s | 0.000968s | 0.000970s | byte equality observed |
| error.test | 10 | 0.000960s | 0.000954s | 0.000949s | byte equality observed |
| error_select.test | 10 | 0.000957s | 0.000960s | 0.000955s | byte equality observed |
| inline_executor.test | 10 | 0.000978s | 0.000976s | 0.000982s | byte equality observed |
| inline_executor_select.test | 10 | 0.000971s | 0.000987s | 0.000975s | byte equality observed |
| inline_or_executor.test | 10 | 0.000977s | 0.000985s | 0.000978s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000974s | 0.000992s | 0.000967s | byte equality observed |
| io_context.test | 1 | 0.001854s | 0.001901s | 0.001865s | byte equality observed |
| io_context_select.test | 1 | 0.002268s | 0.002186s | 0.002257s | byte equality observed |
| io_context_strand.test | 1 | 0.002224s | 0.002212s | 0.002216s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002008s | 0.001987s | 0.001995s | byte equality observed |
| ip_host_name.test | 10 | 0.000995s | 0.001001s | 0.000994s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000943s | 0.000948s | 0.000940s | byte equality observed |
| ip_icmp.test | 10 | 0.000983s | 0.000989s | 0.000966s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000978s | 0.000991s | 0.000958s | byte equality observed |
| ip_multicast.test | 10 | 0.001056s | 0.001060s | 0.001044s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001033s | 0.001042s | 0.001031s | byte equality observed |
| ip_tcp.test | 10 | 0.001446s | 0.001468s | 0.001448s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001385s | 0.001386s | 0.001395s | byte equality observed |
| ip_udp.test | 10 | 0.001079s | 0.001094s | 0.001083s | byte equality observed |
| ip_udp_select.test | 10 | 0.001065s | 0.001083s | 0.001056s | byte equality observed |
| ip_unicast.test | 10 | 0.001037s | 0.001069s | 0.001044s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001012s | 0.001065s | 0.001032s | byte equality observed |
| ip_v6_only.test | 10 | 0.001036s | 0.001091s | 0.001083s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001056s | 0.001054s | 0.001050s | byte equality observed |
| is_read_buffered.test | 10 | 0.001005s | 0.001002s | 0.000964s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001013s | 0.000973s | 0.000959s | byte equality observed |
| is_write_buffered.test | 10 | 0.001018s | 0.000982s | 0.000975s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000977s | 0.000985s | 0.000966s | byte equality observed |
| prepend.test | 10 | 0.001060s | 0.001083s | 0.001066s | byte equality observed |
| prepend_select.test | 10 | 0.001022s | 0.001025s | 0.001018s | byte equality observed |
| read.test | 10 | 0.001435s | 0.001400s | 0.001405s | byte equality observed |
| read_at.test | 10 | 0.001817s | 0.001873s | 0.001662s | byte equality observed |
| read_at_select.test | 10 | 0.001805s | 0.001806s | 0.001638s | byte equality observed |
| read_select.test | 10 | 0.001448s | 0.001431s | 0.001427s | byte equality observed |
| read_until.test | 10 | 0.001194s | 0.001159s | 0.001176s | byte equality observed |
| read_until_select.test | 10 | 0.001199s | 0.001184s | 0.001166s | byte equality observed |
| recycling_allocator.test | 10 | 0.000983s | 0.001001s | 0.001001s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001000s | 0.001013s | 0.000993s | byte equality observed |
| signal_set.test | 10 | 0.001020s | 0.001049s | 0.001007s | byte equality observed |
| signal_set_select.test | 10 | 0.001026s | 0.000999s | 0.001049s | byte equality observed |
| socket_base.test | 10 | 0.001156s | 0.001143s | 0.001135s | byte equality observed |
| socket_base_select.test | 10 | 0.001105s | 0.001110s | 0.001125s | byte equality observed |
| spawn.test | 10 | 0.001224s | 0.001204s | 0.001201s | byte equality observed |
| spawn_select.test | 10 | 0.001190s | 0.001208s | 0.001203s | byte equality observed |
| static_thread_pool.test | 10 | 0.001020s | 0.000979s | 0.001003s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000978s | 0.000939s | 0.000950s | byte equality observed |
| strand.test | 1 | 0.001934s | 0.001873s | 0.001912s | byte equality observed |
| strand_select.test | 1 | 0.001589s | 0.001576s | 0.001708s | byte equality observed |
| streambuf.test | 10 | 0.001030s | 0.001056s | 0.001011s | byte equality observed |
| streambuf_select.test | 10 | 0.000996s | 0.001023s | 0.000986s | byte equality observed |
| thread_pool.test | 10 | 0.002179s | 0.002189s | 0.002176s | byte equality observed |
| thread_pool_select.test | 10 | 0.002179s | 0.002171s | 0.002164s | byte equality observed |
| write.test | 10 | 0.001485s | 0.001460s | 0.001453s | byte equality observed |
| write_at.test | 10 | 0.001603s | 0.001599s | 0.001571s | byte equality observed |
| write_at_select.test | 10 | 0.001589s | 0.001611s | 0.001523s | byte equality observed |
| write_select.test | 10 | 0.001477s | 0.001476s | 0.001430s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
