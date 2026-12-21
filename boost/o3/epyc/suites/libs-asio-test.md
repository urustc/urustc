# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 1.045438 | 5.182096 | 5.191118 | 0.002982 | 0.002810 | 0.002980 |
| any_completion_executor_select.test | RUN | 1.038255 | 5.106465 | 5.604381 | 0.002594 | 0.002826 | 0.002687 |
| any_completion_handler.test | RUN | 1.021613 | 4.543860 | 4.922168 | 0.002189 | 0.002228 | 0.002283 |
| any_completion_handler_select.test | RUN | 1.002024 | 4.738907 | 5.238659 | 0.002212 | 0.002556 | 0.002346 |
| any_io_executor.test | RUN | 1.067524 | 5.607596 | 5.930324 | 0.002468 | 0.003076 | 0.002694 |
| any_io_executor_select.test | RUN | 1.066749 | 5.533523 | 6.275381 | 0.002710 | 0.003197 | 0.002956 |
| append.test | RUN | 0.853039 | 4.295021 | 4.548425 | 0.002074 | 0.002182 | 0.002148 |
| append_select.test | RUN | 0.857833 | 4.548524 | 4.295445 | 0.001900 | 0.002404 | 0.002198 |
| as_tuple.test | RUN | 1.072872 | 5.329916 | 6.041238 | 0.001966 | 0.001891 | 0.002452 |
| as_tuple_select.test | RUN | 1.074323 | 5.284770 | 6.016850 | 0.002290 | 0.002156 | 0.001854 |
| associated_allocator.test | LINK | 0.256383 | 0.516602 | 0.752197 | — | — | — |
| associated_allocator_select.test | LINK | 0.233630 | 0.503012 | 0.755017 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.256605 | 0.573989 | 0.815003 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.261116 | 0.569594 | 0.812285 | — | — | — |
| associated_executor.test | LINK | 0.367779 | 0.934928 | 1.288792 | — | — | — |
| associated_executor_select.test | LINK | 0.369966 | 0.939433 | 1.291189 | — | — | — |
| associated_immediate_executor.test | LINK | 0.344832 | 0.849660 | 1.087357 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.351894 | 0.849035 | 1.100540 | — | — | — |
| associator.test | LINK | 0.193082 | 0.407690 | 0.566326 | — | — | — |
| associator_select.test | LINK | 0.193316 | 0.406509 | 0.565530 | — | — | — |
| awaitable.test | LINK | 0.200056 | 0.420176 | 0.579171 | — | — | — |
| awaitable_select.test | LINK | 0.192859 | 0.400509 | 0.616125 | — | — | — |
| basic_datagram_socket.test | LINK | 0.576736 | 1.285060 | 2.329269 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.584395 | 1.331601 | 2.449193 | — | — | — |
| basic_deadline_timer.test | LINK | 0.694994 | 1.525811 | 2.699749 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.727946 | 1.579960 | 2.654356 | — | — | — |
| basic_file.test | LINK | 0.206241 | 0.420000 | 0.604628 | — | — | — |
| basic_file_select.test | LINK | 0.196564 | 0.421938 | 0.598670 | — | — | — |
| basic_random_access_file.test | LINK | 0.192486 | 0.404060 | 0.583310 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.192334 | 0.394081 | 0.606251 | — | — | — |
| basic_raw_socket.test | LINK | 0.609639 | 1.265437 | 2.351517 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.613858 | 1.266589 | 2.395692 | — | — | — |
| basic_readable_pipe.test | LINK | 0.588797 | 1.210506 | 1.988263 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.627602 | 1.281355 | 2.531343 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.608786 | 1.247608 | 2.283542 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.626684 | 1.264715 | 2.416065 | — | — | — |
| basic_signal_set.test | LINK | 0.541025 | 1.180778 | 1.769365 | — | — | — |
| basic_signal_set_select.test | LINK | 0.581965 | 1.228511 | 2.306162 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.590645 | 1.250644 | 2.281852 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.596926 | 1.280648 | 2.311396 | — | — | — |
| basic_stream_file.test | LINK | 0.199947 | 0.403266 | 0.603768 | — | — | — |
| basic_stream_file_select.test | LINK | 0.207885 | 0.420211 | 0.623952 | — | — | — |
| basic_stream_socket.test | LINK | 0.593547 | 1.277414 | 2.318460 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.620494 | 1.265745 | 2.380091 | — | — | — |
| basic_streambuf.test | LINK | 0.293112 | 0.600374 | 0.901149 | — | — | — |
| basic_streambuf_select.test | LINK | 0.295986 | 0.602926 | 0.903188 | — | — | — |
| basic_waitable_timer.test | LINK | 0.557778 | 1.109936 | 2.196099 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.566693 | 1.140333 | 2.258488 | — | — | — |
| basic_writable_pipe.test | LINK | 0.574245 | 1.201821 | 1.991012 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.606952 | 1.283618 | 2.472419 | — | — | — |
| bind_allocator.test | RUN | 0.940106 | 4.376372 | 4.795132 | 0.002402 | 0.002802 | 0.002310 |
| bind_allocator_select.test | RUN | 0.978236 | 4.496537 | 4.789742 | 0.002220 | 0.002610 | 0.001962 |
| bind_cancellation_slot.test | RUN | 0.947137 | 4.416439 | 4.890196 | 0.001610 | 0.001786 | 0.001717 |
| bind_cancellation_slot_select.test | RUN | 0.948224 | 4.403230 | 4.480103 | 0.001735 | 0.001754 | 0.001612 |
| bind_executor.test | RUN | 0.597425 | 2.935113 | 2.854541 | 0.002416 | 0.002795 | 0.002947 |
| bind_executor_select.test | RUN | 0.594895 | 3.312922 | 3.304774 | 0.002131 | 0.002896 | 0.002202 |
| bind_immediate_executor.test | RUN | 0.438741 | 2.756953 | 2.375348 | 0.001578 | 0.001564 | 0.001622 |
| bind_immediate_executor_select.test | RUN | 0.450270 | 2.492132 | 2.175544 | 0.001554 | 0.001499 | 0.001545 |
| buffer.test | RUN | 0.308304 | 1.054535 | 1.152880 | 0.001556 | 0.001580 | 0.001544 |
| buffer_select.test | RUN | 0.294950 | 1.071535 | 1.171515 | 0.001427 | 0.001555 | 0.001532 |
| buffer_registration.test | LINK | 0.213962 | 0.534512 | 0.682621 | — | — | — |
| buffer_registration_select.test | LINK | 0.213701 | 0.540197 | 0.691349 | — | — | — |
| buffered_read_stream.test | RUN | 0.971480 | 7.197578 | 7.057574 | 0.002006 | 0.002648 | 0.002722 |
| buffered_read_stream_select.test | RUN | 0.976747 | 7.008003 | 7.801836 | 0.001994 | 0.002843 | 0.002686 |
| buffered_stream.test | RUN | 1.941932 | 10.527367 | 11.476476 | 0.002739 | 0.002707 | 0.002781 |
| buffered_stream_select.test | RUN | 1.992828 | 10.530236 | 11.196573 | 0.002416 | 0.002802 | 0.002623 |
| buffered_write_stream.test | RUN | 1.825986 | 9.042640 | 10.036175 | 0.002753 | 0.002548 | 0.002905 |
| buffered_write_stream_select.test | RUN | 1.832789 | 9.230932 | 9.624919 | 0.002923 | 0.002823 | 0.002736 |
| buffers_iterator.test | RUN | 0.484183 | 0.926179 | 1.641803 | 0.002304 | 0.002176 | 0.001979 |
| buffers_iterator_select.test | RUN | 0.489048 | 0.923164 | 1.702445 | 0.002370 | 0.002102 | 0.001907 |
| cancel_after.test | RUN | 1.394984 | 7.136892 | 7.298456 | 0.004012 | 0.004644 | 0.004622 |
| cancel_after_select.test | RUN | 1.439360 | 7.057911 | 7.340697 | 0.003745 | 0.004372 | 0.004595 |
| cancel_at.test | RUN | 1.321078 | 5.818300 | 6.233722 | 0.003363 | 0.003939 | 0.003722 |
| cancel_at_select.test | RUN | 1.201458 | 5.744364 | 6.214101 | 0.003310 | 0.003844 | 0.003747 |
| cancellation_signal.test | LINK | 0.150087 | 0.312637 | 0.443824 | — | — | — |
| cancellation_signal_select.test | LINK | 0.153620 | 0.315947 | 0.454906 | — | — | — |
| cancellation_state.test | LINK | 0.154325 | 0.320187 | 0.450292 | — | — | — |
| cancellation_state_select.test | LINK | 0.253500 | 0.322875 | 0.448658 | — | — | — |
| cancellation_type.test | LINK | 0.196888 | 0.251116 | 0.339154 | — | — | — |
| cancellation_type_select.test | LINK | 0.198667 | 0.253764 | 0.489258 | — | — | — |
| co_composed.test | RUN | 0.205991 | 0.252390 | 0.387619 | 0.002034 | 0.001506 | 0.001632 |
| co_composed_select.test | RUN | 0.198283 | 0.254237 | 0.560133 | 0.001830 | 0.001504 | 0.002106 |
| co_spawn.test | LINK | 0.204224 | 0.253143 | 0.602970 | — | — | — |
| co_spawn_select.test | LINK | 0.205533 | 0.254165 | 0.565263 | — | — | — |
| completion_condition.test | LINK | 0.261377 | 0.419233 | 0.797059 | — | — | — |
| completion_condition_select.test | LINK | 0.258190 | 0.585710 | 0.779867 | — | — | — |
| compose.test | RUN | 1.148580 | 5.568933 | 6.048445 | 0.002569 | 0.002847 | 0.002492 |
| compose_select.test | RUN | 1.173632 | 5.425358 | 5.991700 | 0.002248 | 0.002120 | 0.002491 |
| composed.test | RUN | 1.150623 | 5.480545 | 5.991326 | 0.002367 | 0.002224 | 0.002187 |
| composed_select.test | RUN | 1.100861 | 5.278882 | 5.918295 | 0.002202 | 0.002428 | 0.002126 |
| config.test | RUN | 0.609394 | 3.686003 | 2.750955 | 0.002244 | 0.002051 | 0.002184 |
| config_select.test | RUN | 0.680701 | 3.639447 | 3.259233 | 0.002329 | 0.002094 | 0.002278 |
| connect.test | LINK | 1.990243 | 11.415655 | 12.278283 | — | — | — |
| connect_select.test | LINK | 2.045682 | 11.502881 | 12.363470 | — | — | — |
| connect_pipe.test | RUN | 1.013542 | 4.336296 | 4.698315 | 0.002228 | 0.002158 | 0.001953 |
| connect_pipe_select.test | RUN | 1.006601 | 4.540569 | 5.189565 | 0.002314 | 0.002118 | 0.002310 |
| consign.test | RUN | 0.847354 | 4.302370 | 4.545137 | 0.002136 | 0.002162 | 0.002560 |
| consign_select.test | RUN | 0.859464 | 4.397653 | 4.544477 | 0.002338 | 0.002418 | 0.002354 |
| coroutine.test | LINK | 0.206629 | 0.444846 | 0.670000 | — | — | — |
| coroutine_select.test | LINK | 0.218753 | 0.438440 | 0.635959 | — | — | — |
| deadline_timer.test | RUN | 1.283719 | 5.627515 | 6.096770 | 0.003604 | 0.003716 | 0.004013 |
| deadline_timer_select.test | RUN | 1.311219 | 5.570540 | 6.106543 | 0.003742 | 0.003321 | 0.003928 |
| deferred.test | RUN | 0.226989 | 0.421902 | 0.686556 | 0.002030 | 0.002342 | 0.002350 |
| deferred_select.test | RUN | 0.217637 | 0.420638 | 0.685361 | 0.002036 | 0.002134 | 0.002178 |
| detached.test | LINK | 0.256039 | 0.480001 | 0.730400 | — | — | — |
| detached_select.test | LINK | 0.250800 | 0.509372 | 0.746414 | — | — | — |
| disposition.test | RUN | 0.259663 | 1.123938 | 1.319493 | 0.001668 | 0.002185 | 0.002165 |
| disposition_select.test | RUN | 0.221481 | 1.108098 | 1.271972 | 0.001712 | 0.002332 | 0.002224 |
| error.test | RUN | 0.208587 | 1.053760 | 1.137947 | 0.001615 | 0.002202 | 0.002210 |
| error_select.test | RUN | 0.202770 | 1.041455 | 1.155144 | 0.001652 | 0.002268 | 0.002006 |
| file_base.test | LINK | 0.246836 | 0.866345 | 1.091549 | — | — | — |
| file_base_select.test | LINK | 0.247925 | 0.844812 | 0.962889 | — | — | — |
| fwd_first.test | LINK | 0.555127 | 1.317686 | 2.162897 | — | — | — |
| fwd_last.test | LINK | 0.540897 | 1.239680 | 2.119706 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.204858 | 0.499889 | 0.782224 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.209513 | 0.500151 | 0.780045 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.814285 | 4.130399 | 3.991441 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.818155 | 4.293671 | 3.925368 | — | — | — |
| generic_raw_protocol.test | LINK | 0.826311 | 4.150654 | 4.015668 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.804080 | 4.316028 | 4.043891 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.710427 | 3.553690 | 3.451319 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.698123 | 3.656315 | 3.423254 | — | — | — |
| generic_stream_protocol.test | LINK | 0.762127 | 3.834733 | 3.707327 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.742024 | 4.018730 | 3.683781 | — | — | — |
| high_resolution_timer.test | LINK | 0.336096 | 0.784566 | 1.191811 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.342269 | 0.777818 | 1.254573 | — | — | — |
| immediate.test | LINK | 0.228134 | 0.571303 | 0.744423 | — | — | — |
| immediate_select.test | LINK | 0.230379 | 0.575517 | 0.755355 | — | — | — |
| inline_executor.test | RUN | 0.289569 | 0.893123 | 1.096689 | 0.001461 | 0.001608 | 0.001950 |
| inline_executor_select.test | RUN | 0.289533 | 0.876258 | 1.108091 | 0.001315 | 0.001678 | 0.001587 |
| inline_or_executor.test | RUN | 0.476590 | 2.545101 | 2.043185 | 0.001505 | 0.001662 | 0.001564 |
| inline_or_executor_select.test | RUN | 0.475339 | 2.614087 | 2.236045 | 0.001279 | 0.001660 | 0.001574 |
| io_context.test | RUN | 0.676744 | 3.847568 | 3.541021 | 0.002443 | 0.002698 | 0.002768 |
| io_context_select.test | RUN | 0.688397 | 3.775493 | 3.484365 | 0.002022 | 0.002690 | 0.002608 |
| io_context_strand.test | RUN | 0.625341 | 4.209824 | 3.362974 | 0.002422 | 0.003192 | 0.003326 |
| io_context_strand_select.test | RUN | 0.635947 | 4.090695 | 3.695010 | 0.002072 | 0.003002 | 0.002513 |
| ip_address.test | LINK | 0.237939 | 1.261457 | 1.589207 | — | — | — |
| ip_address_select.test | LINK | 0.236888 | 1.241791 | 1.253212 | — | — | — |
| ip_address_v4.test | LINK | 0.249066 | 1.329534 | 1.053490 | — | — | — |
| ip_address_v4_select.test | LINK | 0.250307 | 1.192693 | 1.024704 | — | — | — |
| ip_address_v6.test | LINK | 0.305053 | 1.109617 | 1.281555 | — | — | — |
| ip_address_v6_select.test | LINK | 0.301293 | 1.113021 | 1.264212 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.210304 | 0.564255 | 0.804754 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.212494 | 0.568272 | 0.811296 | — | — | — |
| ip_basic_resolver.test | LINK | 0.333916 | 0.786114 | 1.184622 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.338417 | 0.831730 | 1.220236 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.117248 | 0.263985 | 0.344964 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.117658 | 0.263949 | 0.346185 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.207805 | 0.538951 | 0.808749 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.208888 | 0.534049 | 0.813068 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.199436 | 0.502110 | 0.818611 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.199678 | 0.506827 | 0.853657 | — | — | — |
| ip_host_name.test | RUN | 0.212692 | 0.672725 | 1.615066 | 0.001463 | 0.001586 | 0.002116 |
| ip_host_name_select.test | RUN | 0.214486 | 0.663530 | 1.533009 | 0.001232 | 0.001604 | 0.001734 |
| ip_icmp.test | RUN | 0.991159 | 8.173063 | 8.719845 | 0.001512 | 0.002318 | 0.002222 |
| ip_icmp_select.test | RUN | 0.994224 | 8.655004 | 8.673612 | 0.001264 | 0.002440 | 0.002212 |
| ip_multicast.test | RUN | 0.597473 | 4.833144 | 5.127983 | 0.001724 | 0.002368 | 0.002256 |
| ip_multicast_select.test | RUN | 0.600791 | 4.751540 | 5.130822 | 0.001354 | 0.002568 | 0.002330 |
| ip_resolver_query_base.test | LINK | 0.141399 | 0.437786 | 0.620284 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.141293 | 0.438889 | 0.615028 | — | — | — |
| ip_tcp.test | RUN | 1.484267 | 13.579504 | 12.999081 | 0.001996 | 0.003334 | 0.003314 |
| ip_tcp_select.test | RUN | 1.477727 | 14.124789 | 12.750393 | 0.002235 | 0.002827 | 0.002929 |
| ip_udp.test | RUN | 1.067498 | 9.805446 | 9.007688 | 0.002369 | 0.002448 | 0.002176 |
| ip_udp_select.test | RUN | 1.068674 | 9.945903 | 8.885765 | 0.002008 | 0.002314 | 0.002252 |
| ip_unicast.test | RUN | 0.821246 | 4.165778 | 4.423047 | 0.002241 | 0.002418 | 0.002318 |
| ip_unicast_select.test | RUN | 0.897701 | 4.395767 | 4.363468 | 0.001919 | 0.002426 | 0.002132 |
| ip_v6_only.test | RUN | 0.911219 | 4.509444 | 4.714519 | 0.002018 | 0.002368 | 0.001872 |
| ip_v6_only_select.test | RUN | 0.935973 | 4.665289 | 4.674858 | 0.001878 | 0.002298 | 0.002115 |
| is_read_buffered.test | RUN | 0.646696 | 1.483268 | 2.728639 | 0.002088 | 0.002230 | 0.001716 |
| is_read_buffered_select.test | RUN | 0.671589 | 1.515419 | 2.782343 | 0.001961 | 0.002134 | 0.001814 |
| is_write_buffered.test | RUN | 0.650908 | 1.521483 | 2.695731 | 0.001965 | 0.002003 | 0.001735 |
| is_write_buffered_select.test | RUN | 0.661447 | 1.456689 | 2.695353 | 0.001620 | 0.002042 | 0.001884 |
| local_basic_endpoint.test | LINK | 0.337522 | 0.817317 | 1.424212 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.330389 | 0.781997 | 1.451887 | — | — | — |
| local_connect_pair.test | LINK | 0.839725 | 4.370541 | 4.309239 | — | — | — |
| local_connect_pair_select.test | LINK | 0.847630 | 4.342235 | 4.330555 | — | — | — |
| local_datagram_protocol.test | LINK | 1.115990 | 5.669089 | 5.740219 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.122925 | 5.778470 | 5.674935 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.124282 | 5.507226 | 5.712615 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.136300 | 5.575176 | 5.716499 | — | — | — |
| local_stream_protocol.test | LINK | 1.063051 | 5.280305 | 5.595153 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.057710 | 5.319659 | 5.559622 | — | — | — |
| placeholders.test | LINK | 0.220645 | 0.435235 | 0.678513 | — | — | — |
| placeholders_select.test | LINK | 0.204603 | 0.442479 | 0.675164 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.562326 | 1.230221 | 1.938434 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.582828 | 1.305267 | 2.382357 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.565261 | 1.233601 | 1.935157 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.610424 | 1.322745 | 2.454607 | — | — | — |
| posix_descriptor_base.test | LINK | 0.231561 | 0.460239 | 0.661965 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.238016 | 0.468066 | 0.662626 | — | — | — |
| posix_stream_descriptor.test | LINK | 1.074470 | 5.348974 | 5.394137 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.070674 | 5.433295 | 5.717508 | — | — | — |
| prepend.test | RUN | 0.832957 | 4.344810 | 4.370092 | 0.002024 | 0.002066 | 0.002274 |
| prepend_select.test | RUN | 0.858442 | 4.462288 | 4.406148 | 0.002170 | 0.002236 | 0.002280 |
| random_access_file.test | LINK | 0.517047 | 1.130520 | 1.513234 | — | — | — |
| random_access_file_select.test | LINK | 0.524495 | 1.173244 | 2.080336 | — | — | — |
| read.test | RUN | 4.170835 | 26.904310 | 24.177010 | 0.003042 | 0.002860 | 0.002635 |
| read_select.test | RUN | 4.221715 | 26.927926 | 24.200299 | 0.002908 | 0.002788 | 0.002569 |
| read_at.test | RUN | 4.010336 | 38.597482 | 33.121371 | 0.003610 | 0.003818 | 0.003682 |
| read_at_select.test | RUN | 4.029588 | 37.989261 | 33.953578 | 0.003474 | 0.003546 | 0.003531 |
| read_until.test | RUN | 1.786709 | 10.163072 | 8.774002 | 0.002146 | 0.002504 | 0.002342 |
| read_until_select.test | RUN | 1.826472 | 10.381354 | 9.132936 | 0.002247 | 0.002710 | 0.002071 |
| readable_pipe.test | LINK | 0.873372 | 4.479048 | 4.112832 | — | — | — |
| readable_pipe_select.test | LINK | 0.913357 | 4.737265 | 4.792586 | — | — | — |
| recycling_allocator.test | RUN | 0.270343 | 0.714082 | 0.954160 | 0.001733 | 0.002091 | 0.002155 |
| recycling_allocator_select.test | RUN | 0.276305 | 0.705750 | 0.972459 | 0.001809 | 0.002046 | 0.002157 |
| redirect_disposition.test | LINK | 1.165418 | 6.302703 | 6.689929 | — | — | — |
| redirect_disposition_select.test | LINK | 1.150717 | 6.235732 | 6.735118 | — | — | — |
| redirect_error.test | LINK | 1.039874 | 5.233251 | 5.826523 | — | — | — |
| redirect_error_select.test | LINK | 1.076244 | 5.224774 | 5.863788 | — | — | — |
| registered_buffer.test | LINK | 0.274044 | 0.576034 | 0.843240 | — | — | — |
| registered_buffer_select.test | LINK | 0.275141 | 0.558688 | 0.842834 | — | — | — |
| signal_set.test | RUN | 0.839477 | 4.297222 | 4.024262 | 0.002122 | 0.002326 | 0.002196 |
| signal_set_select.test | RUN | 0.862736 | 4.431584 | 4.500194 | 0.002076 | 0.002079 | 0.002164 |
| signal_set_base.test | LINK | 0.241315 | 0.452762 | 0.624787 | — | — | — |
| signal_set_base_select.test | LINK | 0.234805 | 0.436583 | 0.614045 | — | — | — |
| socket_base.test | RUN | 1.141921 | 6.879071 | 6.484724 | 0.002140 | 0.002604 | 0.002470 |
| socket_base_select.test | RUN | 1.126683 | 6.675138 | 6.495322 | 0.001774 | 0.002431 | 0.002457 |
| spawn.test | RUN | 1.770182 | 10.413377 | 10.083684 | 0.001872 | 0.002610 | 0.002270 |
| spawn_select.test | RUN | 1.776239 | 10.452351 | 10.006637 | 0.002340 | 0.002504 | 0.002562 |
| static_thread_pool.test | RUN | 0.476721 | 1.079600 | 1.494382 | 0.001886 | 0.002169 | 0.002114 |
| static_thread_pool_select.test | RUN | 0.494907 | 1.153480 | 2.037928 | 0.001841 | 0.002208 | 0.002106 |
| steady_timer.test | LINK | 0.552068 | 1.213795 | 2.211656 | — | — | — |
| steady_timer_select.test | LINK | 0.562628 | 1.241478 | 2.238492 | — | — | — |
| strand.test | RUN | 1.126090 | 5.913873 | 6.387104 | 0.002799 | 0.003266 | 0.003082 |
| strand_select.test | RUN | 1.173866 | 5.853159 | 6.092443 | 0.002410 | 0.002584 | 0.002494 |
| stream_file.test | LINK | 0.511573 | 1.106965 | 1.494078 | — | — | — |
| stream_file_select.test | LINK | 0.534729 | 1.178336 | 2.094140 | — | — | — |
| streambuf.test | RUN | 0.203800 | 0.901401 | 1.118087 | 0.001550 | 0.002088 | 0.002106 |
| streambuf_select.test | RUN | 0.199660 | 0.896627 | 1.082894 | 0.001401 | 0.001494 | 0.001961 |
| system_timer.test | LINK | 0.675638 | 3.627935 | 4.267776 | — | — | — |
| system_timer_select.test | LINK | 0.679227 | 3.641485 | 3.737278 | — | — | — |
| system_context.test | LINK | 0.312472 | 0.694470 | 0.870486 | — | — | — |
| system_context_select.test | LINK | 0.314009 | 0.750974 | 1.106988 | — | — | — |
| system_executor.test | LINK | 0.406146 | 2.121885 | 1.620103 | — | — | — |
| system_executor_select.test | LINK | 0.416635 | 2.090533 | 1.896700 | — | — | — |
| this_coro.test | LINK | 0.120170 | 0.260617 | 0.354352 | — | — | — |
| this_coro_select.test | LINK | 0.122207 | 0.262139 | 0.359872 | — | — | — |
| thread_pool.test | RUN | 0.468602 | 3.775310 | 2.515114 | 0.003238 | 0.003918 | 0.003915 |
| thread_pool_select.test | RUN | 0.488012 | 3.970892 | 3.040869 | 0.003046 | 0.003739 | 0.004138 |
| time_traits.test | LINK | 0.262071 | 0.861670 | 1.323468 | — | — | — |
| time_traits_select.test | LINK | 0.266414 | 0.869655 | 1.216386 | — | — | — |
| ts_buffer.test | LINK | 0.259168 | 0.919962 | 1.287013 | — | — | — |
| ts_buffer_select.test | LINK | 0.259223 | 0.937209 | 1.298613 | — | — | — |
| ts_executor.test | LINK | 0.356405 | 1.300864 | 2.056728 | — | — | — |
| ts_executor_select.test | LINK | 0.378680 | 1.408768 | 2.601094 | — | — | — |
| ts_internet.test | LINK | 0.395325 | 1.398404 | 2.614008 | — | — | — |
| ts_internet_select.test | LINK | 0.395673 | 1.459324 | 2.771238 | — | — | — |
| ts_io_context.test | LINK | 0.311002 | 1.076448 | 1.511567 | — | — | — |
| ts_io_context_select.test | LINK | 0.335841 | 1.169911 | 2.120463 | — | — | — |
| ts_net.test | LINK | 0.465064 | 1.701889 | 3.212896 | — | — | — |
| ts_net_select.test | LINK | 0.473458 | 1.729582 | 3.335797 | — | — | — |
| ts_netfwd.test | LINK | 0.472877 | 1.735321 | 3.255902 | — | — | — |
| ts_netfwd_select.test | LINK | 0.474085 | 1.788930 | 3.292944 | — | — | — |
| ts_socket.test | LINK | 0.394006 | 1.330185 | 2.554588 | — | — | — |
| ts_socket_select.test | LINK | 0.403439 | 1.371554 | 2.551020 | — | — | — |
| ts_timer.test | LINK | 0.350026 | 1.209326 | 2.208003 | — | — | — |
| ts_timer_select.test | LINK | 0.409639 | 1.248869 | 2.236542 | — | — | — |
| use_awaitable.test | LINK | 0.176253 | 0.405956 | 0.573988 | — | — | — |
| use_awaitable_select.test | LINK | 0.194636 | 0.402946 | 0.632944 | — | — | — |
| wait_traits.test | LINK | 0.190726 | 0.409173 | 0.575343 | — | — | — |
| wait_traits_select.test | LINK | 0.192385 | 0.411480 | 0.556699 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.190846 | 0.394239 | 0.596257 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.190652 | 0.414437 | 0.589287 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.197475 | 0.416891 | 0.571429 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.189370 | 0.402618 | 0.598228 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.196513 | 0.412708 | 0.610856 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.185205 | 0.420962 | 0.599629 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.199188 | 0.398555 | 0.584087 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.190658 | 0.414281 | 0.598742 | — | — | — |
| windows_object_handle.test | LINK | 0.513702 | 1.083198 | 1.603932 | — | — | — |
| windows_object_handle_select.test | LINK | 0.539852 | 1.153827 | 2.102721 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.535505 | 1.152618 | 1.694794 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.572276 | 1.243705 | 2.204775 | — | — | — |
| windows_random_access_handle.test | LINK | 0.524192 | 1.068052 | 1.575948 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.537642 | 1.144461 | 2.102197 | — | — | — |
| windows_stream_handle.test | LINK | 0.523873 | 1.073032 | 1.575378 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.536107 | 1.167981 | 2.145141 | — | — | — |
| writable_pipe.test | LINK | 0.892520 | 4.333959 | 4.684107 | — | — | — |
| writable_pipe_select.test | LINK | 0.912871 | 4.554588 | 5.147214 | — | — | — |
| write.test | RUN | 3.977921 | 22.623625 | 24.699597 | 0.003201 | 0.002561 | 0.002991 |
| write_select.test | RUN | 3.998346 | 22.591521 | 25.009089 | 0.003052 | 0.002775 | 0.002830 |
| write_at.test | RUN | 3.866086 | 32.787149 | 32.484823 | 0.003442 | 0.002992 | 0.003501 |
| write_at_select.test | RUN | 3.880175 | 33.388483 | 32.443605 | 0.003429 | 0.003396 | 0.003273 |
| any_executor.test | RUN | 1.412517 | 10.802798 | 9.398185 | 0.002930 | 0.002766 | 0.002462 |
| blocking.test | RUN | 3.013554 | 12.633122 | 20.066543 | 0.008871 | 0.008395 | 0.009129 |
| blocking_adaptation.test | RUN | 1.427563 | 5.623139 | 9.124370 | 0.005012 | 0.004778 | 0.004714 |
| context_as.test | RUN | 0.785209 | 3.889428 | 3.065043 | 0.002372 | 0.002496 | 0.002314 |
| executor.test | RUN | 0.210777 | 0.393806 | 0.638348 | 0.002235 | 0.002072 | 0.001956 |
| inline_exception_handling.test | RUN | 2.644131 | 11.993546 | 18.791600 | 0.005650 | 0.005950 | 0.005841 |
| invocable_archetype.test | RUN | 0.201499 | 0.418934 | 0.596473 | 0.002110 | 0.002285 | 0.002097 |
| mapping.test | RUN | 2.824583 | 11.424396 | 19.615334 | 0.005680 | 0.006092 | 0.006049 |
| outstanding_work.test | RUN | 1.444715 | 5.409030 | 9.184232 | 0.004668 | 0.004831 | 0.005122 |
| prefer_only.test | RUN | 0.444075 | 2.315681 | 2.085644 | 0.002071 | 0.002034 | 0.002087 |
| relationship.test | RUN | 1.022696 | 5.280210 | 9.045838 | 0.003174 | 0.004854 | 0.003279 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 0.988×, 1.020× | 0.991× |
| clang | 0.983× | 0.983×, 0.982× | 1.023× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.002020s | 0.001988s | 0.002030s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001973s | 0.001962s | 0.001993s | byte equality observed |
| any_completion_handler.test | 8 | 0.001518s | 0.001553s | 0.001467s | byte equality observed |
| any_completion_handler_select.test | 8 | 0.001521s | 0.001538s | 0.001499s | byte equality observed |
| any_io_executor.test | 5 | 0.001955s | 0.001958s | 0.002023s | byte equality observed |
| any_io_executor_select.test | 5 | 0.001926s | 0.001977s | 0.001932s | byte equality observed |
| append.test | 10 | 0.001450s | 0.001450s | 0.001379s | byte equality observed |
| append_select.test | 9 | 0.001435s | 0.001434s | 0.001424s | byte equality observed |
| as_tuple.test | 7 | 0.001569s | 0.001616s | 0.001555s | byte equality observed |
| as_tuple_select.test | 8 | 0.001446s | 0.001465s | 0.001463s | byte equality observed |
| bind_allocator.test | 1 | 0.001949s | 0.001981s | 0.001831s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001644s | 0.001677s | 0.001608s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001335s | 0.001311s | 0.001347s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001227s | 0.001222s | 0.001237s | byte equality observed |
| bind_executor.test | 1 | 0.001940s | 0.001883s | 0.001856s | byte equality observed |
| bind_executor_select.test | 1 | 0.002139s | 0.002128s | 0.002132s | byte equality observed |
| bind_immediate_executor.test | 9 | 0.001290s | 0.001342s | 0.001229s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001305s | 0.001307s | 0.001265s | byte equality observed |
| buffer.test | 10 | 0.001264s | 0.001319s | 0.001279s | byte equality observed |
| buffer_select.test | 10 | 0.001267s | 0.001229s | 0.001248s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001618s | 0.001678s | 0.001610s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001607s | 0.001636s | 0.001562s | byte equality observed |
| buffered_stream.test | 10 | 0.001634s | 0.001634s | 0.001648s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001658s | 0.001622s | 0.001592s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001625s | 0.001659s | 0.001610s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001660s | 0.001676s | 0.001596s | byte equality observed |
| buffers_iterator.test | 10 | 0.001260s | 0.001249s | 0.001186s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001152s | 0.001250s | 0.001144s | byte equality observed |
| cancel_after.test | 1 | 0.003720s | 0.003749s | 0.003458s | byte equality observed |
| cancel_after_select.test | 1 | 0.003235s | 0.003195s | 0.003004s | byte equality observed |
| cancel_at.test | 1 | 0.003823s | 0.003990s | 0.003716s | byte equality observed |
| cancel_at_select.test | 1 | 0.003704s | 0.003881s | 0.003525s | byte equality observed |
| co_composed.test | 10 | 0.001203s | 0.001255s | 0.001189s | byte equality observed |
| co_composed_select.test | 10 | 0.001159s | 0.001259s | 0.001157s | byte equality observed |
| compose.test | 1 | 0.001958s | 0.001966s | 0.001937s | byte equality observed |
| compose_select.test | 1 | 0.001609s | 0.001614s | 0.001572s | byte equality observed |
| composed.test | 1 | 0.002239s | 0.002202s | 0.002161s | byte equality observed |
| composed_select.test | 1 | 0.001808s | 0.001746s | 0.001771s | byte equality observed |
| config.test | 10 | 0.001267s | 0.001332s | 0.001257s | byte equality observed |
| config_select.test | 10 | 0.001365s | 0.001264s | 0.001313s | byte equality observed |
| connect_pipe.test | 10 | 0.001386s | 0.001362s | 0.001313s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001350s | 0.001364s | 0.001311s | byte equality observed |
| consign.test | 10 | 0.001332s | 0.001411s | 0.001320s | byte equality observed |
| consign_select.test | 10 | 0.001215s | 0.001302s | 0.001223s | byte equality observed |
| deadline_timer.test | 1 | 0.002739s | 0.002632s | 0.002668s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002400s | 0.002380s | 0.002412s | byte equality observed |
| deferred.test | 10 | 0.001159s | 0.001155s | 0.001160s | byte equality observed |
| deferred_select.test | 10 | 0.001118s | 0.001105s | 0.001113s | byte equality observed |
| disposition.test | 10 | 0.001175s | 0.001177s | 0.001166s | byte equality observed |
| disposition_select.test | 10 | 0.001176s | 0.001179s | 0.001153s | byte equality observed |
| error.test | 10 | 0.001155s | 0.001154s | 0.001130s | byte equality observed |
| error_select.test | 10 | 0.001152s | 0.001137s | 0.001126s | byte equality observed |
| inline_executor.test | 10 | 0.001161s | 0.001158s | 0.001129s | byte equality observed |
| inline_executor_select.test | 10 | 0.001160s | 0.001149s | 0.001147s | byte equality observed |
| inline_or_executor.test | 10 | 0.001163s | 0.001178s | 0.001150s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001169s | 0.001179s | 0.001156s | byte equality observed |
| io_context.test | 1 | 0.002171s | 0.002156s | 0.002171s | byte equality observed |
| io_context_select.test | 1 | 0.002516s | 0.002534s | 0.002535s | byte equality observed |
| io_context_strand.test | 1 | 0.002488s | 0.002548s | 0.002503s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002246s | 0.002322s | 0.002253s | byte equality observed |
| ip_host_name.test | 10 | 0.001174s | 0.001176s | 0.001164s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001121s | 0.001124s | 0.001098s | byte equality observed |
| ip_icmp.test | 10 | 0.001164s | 0.001157s | 0.001123s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001152s | 0.001170s | 0.001110s | byte equality observed |
| ip_multicast.test | 10 | 0.001248s | 0.001251s | 0.001219s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001222s | 0.001224s | 0.001207s | byte equality observed |
| ip_tcp.test | 10 | 0.001743s | 0.001732s | 0.001732s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001665s | 0.001653s | 0.001655s | byte equality observed |
| ip_udp.test | 10 | 0.001266s | 0.001326s | 0.001237s | byte equality observed |
| ip_udp_select.test | 10 | 0.001263s | 0.001431s | 0.001220s | byte equality observed |
| ip_unicast.test | 10 | 0.001221s | 0.001333s | 0.001205s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001263s | 0.001301s | 0.001185s | byte equality observed |
| ip_v6_only.test | 10 | 0.001369s | 0.001344s | 0.001215s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001382s | 0.001367s | 0.001194s | byte equality observed |
| is_read_buffered.test | 10 | 0.001257s | 0.001229s | 0.001149s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001274s | 0.001249s | 0.001240s | byte equality observed |
| is_write_buffered.test | 10 | 0.001300s | 0.001233s | 0.001306s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001247s | 0.001274s | 0.001273s | byte equality observed |
| prepend.test | 10 | 0.001350s | 0.001305s | 0.001351s | byte equality observed |
| prepend_select.test | 10 | 0.001302s | 0.001310s | 0.001250s | byte equality observed |
| read.test | 10 | 0.001797s | 0.001762s | 0.001720s | byte equality observed |
| read_at.test | 9 | 0.002123s | 0.002227s | 0.002165s | byte equality observed |
| read_at_select.test | 9 | 0.002117s | 0.002237s | 0.002204s | byte equality observed |
| read_select.test | 10 | 0.001804s | 0.001715s | 0.001740s | byte equality observed |
| read_until.test | 10 | 0.001477s | 0.001457s | 0.001427s | byte equality observed |
| read_until_select.test | 10 | 0.001478s | 0.001463s | 0.001441s | byte equality observed |
| recycling_allocator.test | 10 | 0.001257s | 0.001246s | 0.001200s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001226s | 0.001195s | 0.001229s | byte equality observed |
| signal_set.test | 10 | 0.001285s | 0.001290s | 0.001248s | byte equality observed |
| signal_set_select.test | 10 | 0.001294s | 0.001306s | 0.001245s | byte equality observed |
| socket_base.test | 10 | 0.001385s | 0.001392s | 0.001359s | byte equality observed |
| socket_base_select.test | 10 | 0.001395s | 0.001354s | 0.001383s | byte equality observed |
| spawn.test | 10 | 0.001479s | 0.001468s | 0.001488s | byte equality observed |
| spawn_select.test | 10 | 0.001464s | 0.001503s | 0.001476s | byte equality observed |
| static_thread_pool.test | 10 | 0.001230s | 0.001220s | 0.001217s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001176s | 0.001159s | 0.001135s | byte equality observed |
| strand.test | 1 | 0.002296s | 0.002245s | 0.002314s | byte equality observed |
| strand_select.test | 1 | 0.001912s | 0.001948s | 0.001882s | byte equality observed |
| streambuf.test | 10 | 0.001272s | 0.001252s | 0.001270s | byte equality observed |
| streambuf_select.test | 10 | 0.001285s | 0.001281s | 0.001256s | byte equality observed |
| thread_pool.test | 8 | 0.002926s | 0.002894s | 0.002927s | byte equality observed |
| thread_pool_select.test | 8 | 0.002925s | 0.002912s | 0.002898s | byte equality observed |
| write.test | 10 | 0.001866s | 0.001799s | 0.001780s | byte equality observed |
| write_at.test | 10 | 0.001967s | 0.001965s | 0.001943s | byte equality observed |
| write_at_select.test | 10 | 0.001981s | 0.001948s | 0.001876s | byte equality observed |
| write_select.test | 10 | 0.001843s | 0.001785s | 0.001801s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
