# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.772043 | 3.770416 | 3.573319 | 0.002738 | 0.002550 | 0.002493 |
| any_completion_executor_select.test | RUN | 0.767651 | 3.821943 | 3.806134 | 0.002598 | 0.002286 | 0.002334 |
| any_completion_handler.test | RUN | 0.795707 | 3.458593 | 3.317625 | 0.002060 | 0.002119 | 0.002026 |
| any_completion_handler_select.test | RUN | 0.761835 | 3.463413 | 3.516639 | 0.002062 | 0.001937 | 0.002062 |
| any_io_executor.test | RUN | 0.818642 | 4.073026 | 3.963899 | 0.001986 | 0.002679 | 0.002531 |
| any_io_executor_select.test | RUN | 0.812693 | 4.045136 | 4.077927 | 0.002402 | 0.002606 | 0.002273 |
| append.test | RUN | 0.637569 | 3.196529 | 2.889537 | 0.001670 | 0.001972 | 0.001626 |
| append_select.test | RUN | 0.648982 | 3.269711 | 2.915750 | 0.001685 | 0.002008 | 0.001996 |
| as_tuple.test | RUN | 0.827878 | 3.897381 | 4.012009 | 0.002007 | 0.001956 | 0.001924 |
| as_tuple_select.test | RUN | 0.849484 | 3.862337 | 4.008919 | 0.001734 | 0.001874 | 0.001832 |
| associated_allocator.test | LINK | 0.184113 | 0.359932 | 0.480209 | — | — | — |
| associated_allocator_select.test | LINK | 0.187749 | 0.356285 | 0.478835 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.205153 | 0.385805 | 0.520155 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.203019 | 0.395062 | 0.516681 | — | — | — |
| associated_executor.test | LINK | 0.328279 | 0.653963 | 0.844655 | — | — | — |
| associated_executor_select.test | LINK | 0.331051 | 0.667649 | 0.826462 | — | — | — |
| associated_immediate_executor.test | LINK | 0.293367 | 0.598386 | 0.728370 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.284568 | 0.609606 | 0.735942 | — | — | — |
| associator.test | LINK | 0.147197 | 0.285530 | 0.394353 | — | — | — |
| associator_select.test | LINK | 0.146936 | 0.289505 | 0.398289 | — | — | — |
| awaitable.test | LINK | 0.155266 | 0.287459 | 0.397495 | — | — | — |
| awaitable_select.test | LINK | 0.162648 | 0.284032 | 0.381030 | — | — | — |
| basic_datagram_socket.test | LINK | 0.443922 | 0.905806 | 1.495992 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.442056 | 0.913564 | 1.521212 | — | — | — |
| basic_deadline_timer.test | LINK | 0.527780 | 1.079990 | 1.665094 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.535816 | 1.093170 | 1.698132 | — | — | — |
| basic_file.test | LINK | 0.147847 | 0.300944 | 0.376581 | — | — | — |
| basic_file_select.test | LINK | 0.147944 | 0.288331 | 0.383332 | — | — | — |
| basic_random_access_file.test | LINK | 0.150960 | 0.287807 | 0.363486 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.147505 | 0.278396 | 0.394509 | — | — | — |
| basic_raw_socket.test | LINK | 0.435903 | 0.898216 | 1.500389 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.452318 | 0.924944 | 1.481113 | — | — | — |
| basic_readable_pipe.test | LINK | 0.425932 | 0.868702 | 1.275582 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.456752 | 0.913389 | 1.549508 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.444793 | 0.898228 | 1.430528 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.436394 | 0.930568 | 1.500101 | — | — | — |
| basic_signal_set.test | LINK | 0.423723 | 0.826979 | 1.155992 | — | — | — |
| basic_signal_set_select.test | LINK | 0.422189 | 0.872343 | 1.415578 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.434292 | 0.885576 | 1.501882 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.438874 | 0.935149 | 1.581778 | — | — | — |
| basic_stream_file.test | LINK | 0.145666 | 0.293225 | 0.379626 | — | — | — |
| basic_stream_file_select.test | LINK | 0.151347 | 0.287848 | 0.382290 | — | — | — |
| basic_stream_socket.test | LINK | 0.460550 | 0.915163 | 1.468325 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.458907 | 0.920975 | 1.459684 | — | — | — |
| basic_streambuf.test | LINK | 0.237062 | 0.432397 | 0.576695 | — | — | — |
| basic_streambuf_select.test | LINK | 0.244211 | 0.422308 | 0.593311 | — | — | — |
| basic_waitable_timer.test | LINK | 0.407902 | 0.836215 | 1.407002 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.411604 | 0.852311 | 1.433596 | — | — | — |
| basic_writable_pipe.test | LINK | 0.419640 | 0.855773 | 1.256717 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.443748 | 0.912877 | 1.536609 | — | — | — |
| bind_allocator.test | RUN | 0.699417 | 3.271955 | 3.209576 | 0.002046 | 0.002222 | 0.002242 |
| bind_allocator_select.test | RUN | 0.685743 | 3.341575 | 3.180284 | 0.002175 | 0.002317 | 0.001782 |
| bind_cancellation_slot.test | RUN | 0.702894 | 3.318911 | 3.285214 | 0.001432 | 0.001593 | 0.001556 |
| bind_cancellation_slot_select.test | RUN | 0.696713 | 3.353805 | 3.127787 | 0.001536 | 0.001556 | 0.001496 |
| bind_executor.test | RUN | 0.468351 | 2.321873 | 1.973862 | 0.002262 | 0.002170 | 0.002116 |
| bind_executor_select.test | RUN | 0.482432 | 2.342613 | 1.950297 | 0.002005 | 0.001951 | 0.001854 |
| bind_immediate_executor.test | RUN | 0.358895 | 1.890162 | 1.234740 | 0.001558 | 0.001367 | 0.001414 |
| bind_immediate_executor_select.test | RUN | 0.369310 | 1.863535 | 1.370641 | 0.001356 | 0.001507 | 0.001402 |
| buffer.test | RUN | 0.235886 | 0.801671 | 0.766384 | 0.001473 | 0.001388 | 0.001367 |
| buffer_select.test | RUN | 0.238341 | 0.807086 | 0.771855 | 0.001330 | 0.001489 | 0.001321 |
| buffer_registration.test | LINK | 0.182677 | 0.444333 | 0.462237 | — | — | — |
| buffer_registration_select.test | LINK | 0.182023 | 0.442432 | 0.461711 | — | — | — |
| buffered_read_stream.test | RUN | 0.782028 | 5.107706 | 4.693941 | 0.001916 | 0.002246 | 0.002444 |
| buffered_read_stream_select.test | RUN | 0.781812 | 5.285285 | 4.586612 | 0.001658 | 0.002401 | 0.002220 |
| buffered_stream.test | RUN | 1.269287 | 7.928487 | 7.861935 | 0.002445 | 0.002198 | 0.002239 |
| buffered_stream_select.test | RUN | 1.300803 | 7.961526 | 7.605823 | 0.002246 | 0.002334 | 0.001916 |
| buffered_write_stream.test | RUN | 1.325563 | 6.801722 | 6.714424 | 0.002190 | 0.002440 | 0.002330 |
| buffered_write_stream_select.test | RUN | 1.337524 | 6.887133 | 6.445912 | 0.001923 | 0.002409 | 0.002402 |
| buffers_iterator.test | RUN | 0.353974 | 0.638329 | 1.110545 | 0.001535 | 0.001802 | 0.001715 |
| buffers_iterator_select.test | RUN | 0.358144 | 0.653654 | 1.113114 | 0.001803 | 0.001784 | 0.001409 |
| cancel_after.test | RUN | 1.074701 | 5.239551 | 5.004282 | 0.004026 | 0.003962 | 0.003480 |
| cancel_after_select.test | RUN | 1.088166 | 5.228109 | 5.016794 | 0.004226 | 0.003922 | 0.003774 |
| cancel_at.test | RUN | 1.061301 | 4.628309 | 4.747582 | 0.004068 | 0.003672 | 0.003516 |
| cancel_at_select.test | RUN | 1.064473 | 4.453987 | 4.713056 | 0.003468 | 0.003390 | 0.003130 |
| cancellation_signal.test | LINK | 0.186614 | 0.245088 | 0.293061 | — | — | — |
| cancellation_signal_select.test | LINK | 0.195152 | 0.241826 | 0.289244 | — | — | — |
| cancellation_state.test | LINK | 0.194201 | 0.246739 | 0.458286 | — | — | — |
| cancellation_state_select.test | LINK | 0.191613 | 0.248507 | 0.451127 | — | — | — |
| cancellation_type.test | LINK | 0.146628 | 0.198121 | 0.402113 | — | — | — |
| cancellation_type_select.test | LINK | 0.149921 | 0.194171 | 0.382247 | — | — | — |
| co_composed.test | RUN | 0.150863 | 0.195097 | 0.379748 | 0.001719 | 0.001430 | 0.001186 |
| co_composed_select.test | RUN | 0.149375 | 0.199576 | 0.396753 | 0.001476 | 0.001662 | 0.001437 |
| co_spawn.test | LINK | 0.151369 | 0.217256 | 0.394508 | — | — | — |
| co_spawn_select.test | LINK | 0.148594 | 0.250824 | 0.383695 | — | — | — |
| completion_condition.test | LINK | 0.189120 | 0.371104 | 0.527255 | — | — | — |
| completion_condition_select.test | LINK | 0.184767 | 0.429675 | 0.524583 | — | — | — |
| compose.test | RUN | 0.867025 | 4.079326 | 4.077771 | 0.002319 | 0.002388 | 0.002255 |
| compose_select.test | RUN | 0.871867 | 4.097735 | 4.094049 | 0.002458 | 0.002062 | 0.002266 |
| composed.test | RUN | 0.851092 | 4.017603 | 3.932381 | 0.002140 | 0.001989 | 0.001722 |
| composed_select.test | RUN | 0.862265 | 4.028451 | 3.911618 | 0.001818 | 0.001980 | 0.001928 |
| config.test | RUN | 0.474285 | 2.615005 | 1.677124 | 0.001842 | 0.002017 | 0.001890 |
| config_select.test | RUN | 0.525883 | 2.845756 | 1.962922 | 0.001846 | 0.001857 | 0.001835 |
| connect.test | LINK | 1.454193 | 8.668090 | 8.442915 | — | — | — |
| connect_select.test | LINK | 1.488613 | 8.720267 | 8.513672 | — | — | — |
| connect_pipe.test | RUN | 0.731847 | 3.291144 | 3.145374 | 0.001694 | 0.001986 | 0.002056 |
| connect_pipe_select.test | RUN | 0.753018 | 3.420206 | 3.342475 | 0.001687 | 0.001904 | 0.001878 |
| consign.test | RUN | 0.615057 | 3.163300 | 2.811177 | 0.001866 | 0.001873 | 0.002010 |
| consign_select.test | RUN | 0.637167 | 3.245537 | 2.805178 | 0.001937 | 0.001759 | 0.001611 |
| coroutine.test | LINK | 0.152666 | 0.328093 | 0.411775 | — | — | — |
| coroutine_select.test | LINK | 0.151629 | 0.335954 | 0.432473 | — | — | — |
| deadline_timer.test | RUN | 0.934099 | 4.183459 | 4.086510 | 0.003179 | 0.003652 | 0.003326 |
| deadline_timer_select.test | RUN | 0.927723 | 4.149027 | 4.057366 | 0.003096 | 0.003523 | 0.003147 |
| deferred.test | RUN | 0.168282 | 0.315592 | 0.438202 | 0.001566 | 0.001880 | 0.001810 |
| deferred_select.test | RUN | 0.163628 | 0.319722 | 0.452159 | 0.001835 | 0.001911 | 0.001717 |
| detached.test | LINK | 0.189836 | 0.355311 | 0.492410 | — | — | — |
| detached_select.test | LINK | 0.192215 | 0.364814 | 0.475328 | — | — | — |
| disposition.test | RUN | 0.177861 | 0.813228 | 0.850494 | 0.001460 | 0.001892 | 0.001850 |
| disposition_select.test | RUN | 0.181801 | 0.801341 | 0.848914 | 0.001589 | 0.001942 | 0.001877 |
| error.test | RUN | 0.167012 | 0.787938 | 0.761655 | 0.001426 | 0.001781 | 0.001824 |
| error_select.test | RUN | 0.169459 | 0.776772 | 0.729132 | 0.001538 | 0.001836 | 0.001918 |
| file_base.test | LINK | 0.210122 | 0.656093 | 0.748297 | — | — | — |
| file_base_select.test | LINK | 0.209951 | 0.589542 | 0.665634 | — | — | — |
| fwd_first.test | LINK | 0.457816 | 1.019495 | 1.455190 | — | — | — |
| fwd_last.test | LINK | 0.459335 | 0.928814 | 1.457148 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.184055 | 0.383196 | 0.513143 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.179718 | 0.386504 | 0.517508 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.662231 | 3.278375 | 2.810630 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.659050 | 3.396527 | 2.798162 | — | — | — |
| generic_raw_protocol.test | LINK | 0.668953 | 3.272550 | 2.826997 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.675103 | 3.414997 | 2.797737 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.585116 | 2.791703 | 2.411536 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.581981 | 2.853040 | 2.414234 | — | — | — |
| generic_stream_protocol.test | LINK | 0.622149 | 3.084280 | 2.610811 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.626449 | 3.177583 | 2.592074 | — | — | — |
| high_resolution_timer.test | LINK | 0.294353 | 0.575986 | 0.820100 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.297172 | 0.599238 | 0.837196 | — | — | — |
| immediate.test | LINK | 0.198744 | 0.439241 | 0.499956 | — | — | — |
| immediate_select.test | LINK | 0.198207 | 0.435722 | 0.509494 | — | — | — |
| inline_executor.test | RUN | 0.235783 | 0.679353 | 0.761385 | 0.001488 | 0.001438 | 0.001444 |
| inline_executor_select.test | RUN | 0.238374 | 0.680929 | 0.760453 | 0.001462 | 0.001437 | 0.001432 |
| inline_or_executor.test | RUN | 0.391158 | 1.978971 | 1.442030 | 0.001401 | 0.001472 | 0.001438 |
| inline_or_executor_select.test | RUN | 0.404329 | 2.040949 | 1.565080 | 0.001463 | 0.001452 | 0.001368 |
| io_context.test | RUN | 0.557959 | 3.088163 | 2.498896 | 0.002252 | 0.002423 | 0.002407 |
| io_context_select.test | RUN | 0.571343 | 3.096886 | 2.506724 | 0.002212 | 0.002330 | 0.002194 |
| io_context_strand.test | RUN | 0.520676 | 2.545915 | 2.157907 | 0.002388 | 0.002369 | 0.002337 |
| io_context_strand_select.test | RUN | 0.525487 | 2.515812 | 2.161742 | 0.002278 | 0.002214 | 0.002236 |
| ip_address.test | LINK | 0.200246 | 0.606566 | 0.638818 | — | — | — |
| ip_address_select.test | LINK | 0.210395 | 0.601123 | 0.644080 | — | — | — |
| ip_address_v4.test | LINK | 0.204374 | 0.632736 | 0.688426 | — | — | — |
| ip_address_v4_select.test | LINK | 0.201057 | 0.636363 | 0.696128 | — | — | — |
| ip_address_v6.test | LINK | 0.263997 | 0.827063 | 0.849004 | — | — | — |
| ip_address_v6_select.test | LINK | 0.259114 | 0.829483 | 0.849936 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.184913 | 0.405926 | 0.547436 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.186027 | 0.410038 | 0.546041 | — | — | — |
| ip_basic_resolver.test | LINK | 0.287252 | 0.586528 | 0.843702 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.290059 | 0.592865 | 0.857274 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.103033 | 0.195824 | 0.332375 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.103989 | 0.194881 | 0.267123 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.180097 | 0.390830 | 0.909728 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.176481 | 0.394717 | 0.907400 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.169252 | 0.380311 | 0.856518 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.170252 | 0.382473 | 0.873727 | — | — | — |
| ip_host_name.test | RUN | 0.183179 | 0.502872 | 0.974016 | 0.001413 | 0.001440 | 0.001764 |
| ip_host_name_select.test | RUN | 0.181567 | 0.510217 | 0.988079 | 0.001378 | 0.001369 | 0.001837 |
| ip_icmp.test | RUN | 0.800030 | 6.254875 | 6.182532 | 0.001472 | 0.001971 | 0.001611 |
| ip_icmp_select.test | RUN | 0.792239 | 6.766941 | 6.101063 | 0.001402 | 0.002034 | 0.001830 |
| ip_multicast.test | RUN | 0.477840 | 3.467036 | 3.481825 | 0.001497 | 0.002050 | 0.002086 |
| ip_multicast_select.test | RUN | 0.491373 | 3.421478 | 3.448247 | 0.001550 | 0.001996 | 0.002040 |
| ip_resolver_query_base.test | LINK | 0.119116 | 0.311246 | 0.397702 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.122091 | 0.311679 | 0.459846 | — | — | — |
| ip_tcp.test | RUN | 1.172045 | 10.233552 | 9.341268 | 0.002098 | 0.002851 | 0.002728 |
| ip_tcp_select.test | RUN | 1.200379 | 10.639406 | 8.977117 | 0.001916 | 0.002844 | 0.002582 |
| ip_udp.test | RUN | 0.834019 | 7.288142 | 6.317856 | 0.001610 | 0.002103 | 0.002088 |
| ip_udp_select.test | RUN | 0.839783 | 7.422420 | 6.116963 | 0.001564 | 0.002124 | 0.001996 |
| ip_unicast.test | RUN | 0.447571 | 3.220702 | 2.962909 | 0.001511 | 0.001962 | 0.001408 |
| ip_unicast_select.test | RUN | 0.447842 | 3.296485 | 2.910726 | 0.001504 | 0.002158 | 0.001885 |
| ip_v6_only.test | RUN | 0.459454 | 3.265856 | 3.134802 | 0.001483 | 0.002278 | 0.001800 |
| ip_v6_only_select.test | RUN | 0.480100 | 3.501973 | 3.138928 | 0.001561 | 0.001985 | 0.002006 |
| is_read_buffered.test | RUN | 0.329773 | 1.094017 | 1.745122 | 0.001394 | 0.001990 | 0.001682 |
| is_read_buffered_select.test | RUN | 0.336697 | 1.066145 | 1.764093 | 0.001435 | 0.001963 | 0.001693 |
| is_write_buffered.test | RUN | 0.328572 | 1.062275 | 1.632093 | 0.001356 | 0.001952 | 0.001772 |
| is_write_buffered_select.test | RUN | 0.329514 | 1.094915 | 1.707632 | 0.001440 | 0.001871 | 0.001867 |
| local_basic_endpoint.test | LINK | 0.171287 | 0.605725 | 0.904393 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.186749 | 0.597530 | 0.904280 | — | — | — |
| local_connect_pair.test | LINK | 0.518105 | 3.253405 | 2.886113 | — | — | — |
| local_connect_pair_select.test | LINK | 0.570868 | 3.244018 | 2.848216 | — | — | — |
| local_datagram_protocol.test | LINK | 0.842526 | 4.295310 | 4.008868 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.837541 | 4.336233 | 3.970893 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.845769 | 4.128060 | 3.970992 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.843096 | 4.193109 | 3.980000 | — | — | — |
| local_stream_protocol.test | LINK | 0.790342 | 3.965330 | 3.721367 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.791814 | 3.998387 | 3.726783 | — | — | — |
| placeholders.test | LINK | 0.164899 | 0.337563 | 0.452305 | — | — | — |
| placeholders_select.test | LINK | 0.161226 | 0.316832 | 0.408673 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.411093 | 0.871409 | 1.246836 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.430101 | 0.932086 | 1.524286 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.422673 | 0.897912 | 1.253457 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.432156 | 0.958124 | 1.528257 | — | — | — |
| posix_descriptor_base.test | LINK | 0.182000 | 0.329574 | 0.432362 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.175210 | 0.328175 | 0.394621 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.796014 | 3.997756 | 3.760345 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.810603 | 4.057383 | 3.837841 | — | — | — |
| prepend.test | RUN | 0.620779 | 3.220182 | 2.980358 | 0.001651 | 0.001990 | 0.001914 |
| prepend_select.test | RUN | 0.633594 | 3.288179 | 2.973100 | 0.001870 | 0.001950 | 0.001608 |
| random_access_file.test | LINK | 0.381605 | 0.803272 | 1.002712 | — | — | — |
| random_access_file_select.test | LINK | 0.394788 | 0.871887 | 1.329198 | — | — | — |
| read.test | RUN | 3.102788 | 21.266367 | 17.134216 | 0.002393 | 0.002496 | 0.002478 |
| read_select.test | RUN | 3.113728 | 21.191672 | 17.538834 | 0.002762 | 0.002145 | 0.002590 |
| read_at.test | RUN | 2.947888 | 30.612072 | 23.548435 | 0.003051 | 0.003150 | 0.002862 |
| read_at_select.test | RUN | 2.962923 | 30.287007 | 23.797575 | 0.002743 | 0.003099 | 0.002866 |
| read_until.test | RUN | 1.357065 | 8.039066 | 6.029157 | 0.001942 | 0.001934 | 0.002128 |
| read_until_select.test | RUN | 1.369994 | 8.085358 | 6.223381 | 0.001940 | 0.001893 | 0.001970 |
| readable_pipe.test | LINK | 0.650882 | 3.345554 | 2.879344 | — | — | — |
| readable_pipe_select.test | LINK | 0.674202 | 3.480508 | 3.105300 | — | — | — |
| recycling_allocator.test | RUN | 0.208570 | 0.502156 | 0.619289 | 0.001711 | 0.001998 | 0.001782 |
| recycling_allocator_select.test | RUN | 0.211313 | 0.482742 | 0.617422 | 0.001605 | 0.001928 | 0.001836 |
| redirect_disposition.test | LINK | 0.866908 | 4.583557 | 4.500095 | — | — | — |
| redirect_disposition_select.test | LINK | 0.873962 | 4.556748 | 4.405464 | — | — | — |
| redirect_error.test | LINK | 0.789105 | 3.775826 | 3.885759 | — | — | — |
| redirect_error_select.test | LINK | 0.797625 | 3.778296 | 3.891659 | — | — | — |
| registered_buffer.test | LINK | 0.208840 | 0.418178 | 0.603374 | — | — | — |
| registered_buffer_select.test | LINK | 0.208035 | 0.412873 | 0.527373 | — | — | — |
| signal_set.test | RUN | 0.629635 | 3.208163 | 2.728755 | 0.001911 | 0.001936 | 0.001923 |
| signal_set_select.test | RUN | 0.662719 | 3.366526 | 2.984554 | 0.001639 | 0.001978 | 0.001802 |
| signal_set_base.test | LINK | 0.184713 | 0.335110 | 0.418338 | — | — | — |
| signal_set_base_select.test | LINK | 0.180685 | 0.339923 | 0.420875 | — | — | — |
| socket_base.test | RUN | 0.858299 | 5.005135 | 4.240046 | 0.001610 | 0.001894 | 0.002020 |
| socket_base_select.test | RUN | 0.840847 | 4.844501 | 4.245117 | 0.002092 | 0.002026 | 0.002140 |
| spawn.test | RUN | 1.346757 | 7.720989 | 7.049204 | 0.001958 | 0.002060 | 0.002222 |
| spawn_select.test | RUN | 1.339790 | 7.579782 | 7.009451 | 0.001917 | 0.002048 | 0.002106 |
| static_thread_pool.test | RUN | 0.379091 | 0.779505 | 0.965810 | 0.001813 | 0.001700 | 0.001899 |
| static_thread_pool_select.test | RUN | 0.399367 | 0.819608 | 1.293380 | 0.001515 | 0.001745 | 0.001991 |
| steady_timer.test | LINK | 0.419105 | 0.850080 | 1.395250 | — | — | — |
| steady_timer_select.test | LINK | 0.431931 | 0.891015 | 1.426750 | — | — | — |
| strand.test | RUN | 0.871913 | 4.441687 | 4.320745 | 0.002464 | 0.002521 | 0.002980 |
| strand_select.test | RUN | 0.880578 | 4.383759 | 4.254636 | 0.002342 | 0.002319 | 0.002792 |
| stream_file.test | LINK | 0.389191 | 0.804639 | 1.030678 | — | — | — |
| stream_file_select.test | LINK | 0.407985 | 0.878146 | 1.289737 | — | — | — |
| streambuf.test | RUN | 0.169444 | 0.602874 | 0.731332 | 0.001469 | 0.001467 | 0.001830 |
| streambuf_select.test | RUN | 0.167284 | 0.544990 | 0.716294 | 0.001332 | 0.001421 | 0.001712 |
| system_timer.test | LINK | 0.559075 | 2.849674 | 2.636393 | — | — | — |
| system_timer_select.test | LINK | 0.551202 | 2.841339 | 2.640781 | — | — | — |
| system_context.test | LINK | 0.261766 | 0.515034 | 0.608740 | — | — | — |
| system_context_select.test | LINK | 0.272314 | 0.572366 | 0.742792 | — | — | — |
| system_executor.test | LINK | 0.333140 | 1.669907 | 1.159420 | — | — | — |
| system_executor_select.test | LINK | 0.344055 | 1.648565 | 1.294976 | — | — | — |
| this_coro.test | LINK | 0.104863 | 0.198778 | 0.236670 | — | — | — |
| this_coro_select.test | LINK | 0.105789 | 0.199596 | 0.239679 | — | — | — |
| thread_pool.test | RUN | 0.388513 | 2.138839 | 1.490029 | 0.002838 | 0.003068 | 0.002536 |
| thread_pool_select.test | RUN | 0.402798 | 2.320260 | 1.610543 | 0.002743 | 0.003494 | 0.002630 |
| time_traits.test | LINK | 0.229916 | 0.589832 | 0.480753 | — | — | — |
| time_traits_select.test | LINK | 0.232170 | 0.606988 | 0.480696 | — | — | — |
| ts_buffer.test | LINK | 0.223788 | 0.652674 | 0.519123 | — | — | — |
| ts_buffer_select.test | LINK | 0.217805 | 0.670094 | 0.569677 | — | — | — |
| ts_executor.test | LINK | 0.296704 | 0.944662 | 1.274484 | — | — | — |
| ts_executor_select.test | LINK | 0.306546 | 0.996889 | 1.645756 | — | — | — |
| ts_internet.test | LINK | 0.325793 | 1.032139 | 1.343375 | — | — | — |
| ts_internet_select.test | LINK | 0.329879 | 1.001367 | 1.701117 | — | — | — |
| ts_io_context.test | LINK | 0.265828 | 0.769371 | 1.039933 | — | — | — |
| ts_io_context_select.test | LINK | 0.275061 | 0.836319 | 1.288578 | — | — | — |
| ts_net.test | LINK | 0.389421 | 1.211637 | 2.040771 | — | — | — |
| ts_net_select.test | LINK | 0.394768 | 1.247694 | 2.083321 | — | — | — |
| ts_netfwd.test | LINK | 0.399258 | 1.216247 | 2.040659 | — | — | — |
| ts_netfwd_select.test | LINK | 0.418191 | 1.267206 | 2.085150 | — | — | — |
| ts_socket.test | LINK | 0.323264 | 0.976370 | 1.578916 | — | — | — |
| ts_socket_select.test | LINK | 0.326421 | 1.004868 | 1.596087 | — | — | — |
| ts_timer.test | LINK | 0.284829 | 0.872990 | 1.367800 | — | — | — |
| ts_timer_select.test | LINK | 0.288198 | 0.908344 | 1.344685 | — | — | — |
| use_awaitable.test | LINK | 0.102491 | 0.289129 | 0.399304 | — | — | — |
| use_awaitable_select.test | LINK | 0.103781 | 0.291781 | 0.358642 | — | — | — |
| wait_traits.test | LINK | 0.102967 | 0.289843 | 0.396006 | — | — | — |
| wait_traits_select.test | LINK | 0.102211 | 0.291860 | 0.365157 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.105871 | 0.289140 | 0.369530 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.103838 | 0.290534 | 0.400351 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.106717 | 0.287882 | 0.394143 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.106661 | 0.304177 | 0.363578 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.101192 | 0.301217 | 0.368864 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.130069 | 0.297749 | 0.368435 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.150629 | 0.284964 | 0.381633 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.148311 | 0.290170 | 0.391038 | — | — | — |
| windows_object_handle.test | LINK | 0.394557 | 0.800600 | 1.003034 | — | — | — |
| windows_object_handle_select.test | LINK | 0.394359 | 0.855454 | 1.302942 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.414855 | 0.853086 | 1.104610 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.436339 | 0.918082 | 1.401917 | — | — | — |
| windows_random_access_handle.test | LINK | 0.394768 | 0.798787 | 0.987657 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.405166 | 0.846025 | 1.285770 | — | — | — |
| windows_stream_handle.test | LINK | 0.390689 | 0.802989 | 0.997725 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.407462 | 0.867611 | 1.289477 | — | — | — |
| writable_pipe.test | LINK | 0.678636 | 3.264940 | 3.081201 | — | — | — |
| writable_pipe_select.test | LINK | 0.696189 | 3.393219 | 3.259585 | — | — | — |
| write.test | RUN | 3.016813 | 17.645775 | 16.903644 | 0.002654 | 0.002649 | 0.002452 |
| write_select.test | RUN | 3.027479 | 17.523868 | 17.183584 | 0.002673 | 0.002782 | 0.002436 |
| write_at.test | RUN | 2.914323 | 25.640159 | 21.572103 | 0.002833 | 0.002661 | 0.002740 |
| write_at_select.test | RUN | 2.940504 | 25.444338 | 22.142395 | 0.002860 | 0.002607 | 0.002750 |
| any_executor.test | RUN | 1.094319 | 8.507015 | 6.515972 | 0.002758 | 0.002537 | 0.002634 |
| blocking.test | RUN | 2.031366 | 9.778345 | 13.649076 | 0.007292 | 0.006391 | 0.007691 |
| blocking_adaptation.test | RUN | 1.008329 | 4.180408 | 6.439613 | 0.003898 | 0.004341 | 0.004153 |
| context_as.test | RUN | 0.578038 | 2.998612 | 2.201145 | 0.002098 | 0.002179 | 0.002124 |
| executor.test | RUN | 0.160723 | 0.296010 | 0.417492 | 0.001766 | 0.001973 | 0.001776 |
| inline_exception_handling.test | RUN | 2.115594 | 9.179321 | 12.756279 | 0.005193 | 0.005145 | 0.006496 |
| invocable_archetype.test | RUN | 0.149664 | 0.307258 | 0.399753 | 0.001864 | 0.001869 | 0.001822 |
| mapping.test | RUN | 2.087640 | 9.109073 | 13.910036 | 0.005200 | 0.005285 | 0.005225 |
| outstanding_work.test | RUN | 0.912230 | 3.910779 | 6.084788 | 0.004082 | 0.004182 | 0.004232 |
| prefer_only.test | RUN | 0.327519 | 1.692753 | 1.424958 | 0.001746 | 0.002012 | 0.001851 |
| relationship.test | RUN | 0.699419 | 3.535114 | 6.071556 | 0.003890 | 0.003033 | 0.003000 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 1.001×, 0.993× | 1.005× |
| clang | 0.996× | 0.999×, 0.993× | 0.988× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 6 | 0.001592s | 0.001603s | 0.001570s | byte equality observed |
| any_completion_executor_select.test | 10 | 0.001566s | 0.001551s | 0.001588s | byte equality observed |
| any_completion_handler.test | 8 | 0.001266s | 0.001267s | 0.001254s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001260s | 0.001254s | 0.001220s | byte equality observed |
| any_io_executor.test | 5 | 0.001574s | 0.001576s | 0.001604s | byte equality observed |
| any_io_executor_select.test | 2 | 0.001600s | 0.001559s | 0.001590s | byte equality observed |
| append.test | 9 | 0.001208s | 0.001186s | 0.001197s | byte equality observed |
| append_select.test | 10 | 0.001178s | 0.001152s | 0.001130s | byte equality observed |
| as_tuple.test | 8 | 0.001281s | 0.001269s | 0.001286s | byte equality observed |
| as_tuple_select.test | 9 | 0.001192s | 0.001227s | 0.001238s | byte equality observed |
| bind_allocator.test | 1 | 0.001657s | 0.001692s | 0.001668s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001361s | 0.001405s | 0.001485s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001154s | 0.001266s | 0.001114s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001053s | 0.001085s | 0.001046s | byte equality observed |
| bind_executor.test | 1 | 0.001716s | 0.001688s | 0.001664s | byte equality observed |
| bind_executor_select.test | 1 | 0.001986s | 0.002010s | 0.001965s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001065s | 0.001134s | 0.001052s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001045s | 0.001094s | 0.001039s | byte equality observed |
| buffer.test | 10 | 0.001018s | 0.001045s | 0.001010s | byte equality observed |
| buffer_select.test | 10 | 0.001024s | 0.001033s | 0.001014s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001359s | 0.001347s | 0.001360s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001303s | 0.001292s | 0.001290s | byte equality observed |
| buffered_stream.test | 10 | 0.001344s | 0.001300s | 0.001319s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001322s | 0.001322s | 0.001362s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001340s | 0.001314s | 0.001341s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001319s | 0.001321s | 0.001275s | byte equality observed |
| buffers_iterator.test | 10 | 0.001026s | 0.001021s | 0.001002s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000983s | 0.000960s | 0.000970s | byte equality observed |
| cancel_after.test | 1 | 0.003582s | 0.003461s | 0.003442s | byte equality observed |
| cancel_after_select.test | 1 | 0.003086s | 0.003056s | 0.002927s | byte equality observed |
| cancel_at.test | 1 | 0.003899s | 0.003760s | 0.003740s | byte equality observed |
| cancel_at_select.test | 1 | 0.003724s | 0.003627s | 0.003546s | byte equality observed |
| co_composed.test | 10 | 0.001023s | 0.001031s | 0.001037s | byte equality observed |
| co_composed_select.test | 10 | 0.000982s | 0.000974s | 0.000979s | byte equality observed |
| compose.test | 1 | 0.001756s | 0.001775s | 0.001730s | byte equality observed |
| compose_select.test | 1 | 0.001450s | 0.001436s | 0.001463s | byte equality observed |
| composed.test | 1 | 0.002119s | 0.002033s | 0.002108s | byte equality observed |
| composed_select.test | 1 | 0.001699s | 0.001661s | 0.001539s | byte equality observed |
| config.test | 9 | 0.001128s | 0.001105s | 0.001050s | byte equality observed |
| config_select.test | 10 | 0.001030s | 0.001089s | 0.001048s | byte equality observed |
| connect_pipe.test | 10 | 0.001113s | 0.001119s | 0.001071s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001083s | 0.001088s | 0.001082s | byte equality observed |
| consign.test | 10 | 0.001068s | 0.001079s | 0.001084s | byte equality observed |
| consign_select.test | 10 | 0.001007s | 0.001053s | 0.001069s | byte equality observed |
| deadline_timer.test | 1 | 0.002477s | 0.002446s | 0.002492s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002260s | 0.002260s | 0.002233s | byte equality observed |
| deferred.test | 10 | 0.000997s | 0.001013s | 0.001031s | byte equality observed |
| deferred_select.test | 10 | 0.000946s | 0.000934s | 0.000956s | byte equality observed |
| disposition.test | 10 | 0.000999s | 0.000999s | 0.000990s | byte equality observed |
| disposition_select.test | 10 | 0.001002s | 0.001025s | 0.000981s | byte equality observed |
| error.test | 10 | 0.000979s | 0.001012s | 0.000972s | byte equality observed |
| error_select.test | 10 | 0.000972s | 0.000980s | 0.000968s | byte equality observed |
| inline_executor.test | 10 | 0.000983s | 0.000997s | 0.000981s | byte equality observed |
| inline_executor_select.test | 10 | 0.000988s | 0.000996s | 0.000980s | byte equality observed |
| inline_or_executor.test | 10 | 0.000993s | 0.001002s | 0.000989s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001003s | 0.001019s | 0.000979s | byte equality observed |
| io_context.test | 1 | 0.001946s | 0.002032s | 0.001953s | byte equality observed |
| io_context_select.test | 1 | 0.002280s | 0.001997s | 0.002282s | byte equality observed |
| io_context_strand.test | 1 | 0.002348s | 0.002322s | 0.002249s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002098s | 0.002056s | 0.002122s | byte equality observed |
| ip_host_name.test | 10 | 0.001015s | 0.001033s | 0.001042s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000992s | 0.000994s | 0.000966s | byte equality observed |
| ip_icmp.test | 10 | 0.001024s | 0.001031s | 0.000978s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000998s | 0.001065s | 0.000981s | byte equality observed |
| ip_multicast.test | 10 | 0.001084s | 0.001134s | 0.001115s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001064s | 0.001136s | 0.001083s | byte equality observed |
| ip_tcp.test | 10 | 0.001521s | 0.001502s | 0.001534s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001461s | 0.001458s | 0.001476s | byte equality observed |
| ip_udp.test | 10 | 0.001114s | 0.001156s | 0.001166s | byte equality observed |
| ip_udp_select.test | 10 | 0.001098s | 0.001159s | 0.001116s | byte equality observed |
| ip_unicast.test | 10 | 0.001094s | 0.001112s | 0.001069s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001070s | 0.001104s | 0.001065s | byte equality observed |
| ip_v6_only.test | 10 | 0.001090s | 0.001118s | 0.001140s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001110s | 0.001058s | 0.001098s | byte equality observed |
| is_read_buffered.test | 10 | 0.000997s | 0.001016s | 0.000981s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001024s | 0.000988s | 0.000981s | byte equality observed |
| is_write_buffered.test | 10 | 0.001008s | 0.000998s | 0.000995s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001004s | 0.001006s | 0.000984s | byte equality observed |
| prepend.test | 10 | 0.001078s | 0.001087s | 0.001067s | byte equality observed |
| prepend_select.test | 10 | 0.001038s | 0.001065s | 0.001028s | byte equality observed |
| read.test | 10 | 0.001490s | 0.001440s | 0.001412s | byte equality observed |
| read_at.test | 10 | 0.001770s | 0.001862s | 0.001691s | byte equality observed |
| read_at_select.test | 10 | 0.001762s | 0.001858s | 0.001627s | byte equality observed |
| read_select.test | 10 | 0.001507s | 0.001423s | 0.001452s | byte equality observed |
| read_until.test | 10 | 0.001220s | 0.001199s | 0.001238s | byte equality observed |
| read_until_select.test | 10 | 0.001170s | 0.001204s | 0.001236s | byte equality observed |
| recycling_allocator.test | 10 | 0.001000s | 0.001019s | 0.001024s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001021s | 0.001020s | 0.001019s | byte equality observed |
| signal_set.test | 10 | 0.001035s | 0.001054s | 0.001077s | byte equality observed |
| signal_set_select.test | 10 | 0.001033s | 0.001038s | 0.001065s | byte equality observed |
| socket_base.test | 10 | 0.001134s | 0.001144s | 0.001193s | byte equality observed |
| socket_base_select.test | 10 | 0.001122s | 0.001115s | 0.001105s | byte equality observed |
| spawn.test | 10 | 0.001220s | 0.001213s | 0.001223s | byte equality observed |
| spawn_select.test | 10 | 0.001239s | 0.001210s | 0.001232s | byte equality observed |
| static_thread_pool.test | 10 | 0.001012s | 0.000975s | 0.000986s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000988s | 0.000970s | 0.000960s | byte equality observed |
| strand.test | 1 | 0.001980s | 0.002037s | 0.002001s | byte equality observed |
| strand_select.test | 1 | 0.001707s | 0.001644s | 0.001618s | byte equality observed |
| streambuf.test | 10 | 0.001042s | 0.001068s | 0.001066s | byte equality observed |
| streambuf_select.test | 10 | 0.001035s | 0.001027s | 0.001044s | byte equality observed |
| thread_pool.test | 10 | 0.002238s | 0.002261s | 0.002272s | byte equality observed |
| thread_pool_select.test | 10 | 0.002241s | 0.002214s | 0.002259s | byte equality observed |
| write.test | 10 | 0.001527s | 0.001445s | 0.001493s | byte equality observed |
| write_at.test | 10 | 0.001636s | 0.001621s | 0.001600s | byte equality observed |
| write_at_select.test | 10 | 0.001623s | 0.001602s | 0.001593s | byte equality observed |
| write_select.test | 10 | 0.001520s | 0.001502s | 0.001497s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
