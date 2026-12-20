# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.737789 | 3.946678 | 3.664160 | 0.002084 | 0.002618 | 0.002682 |
| any_completion_executor_select.test | RUN | 0.760768 | 3.842217 | 3.886113 | 0.001837 | 0.002290 | 0.002594 |
| any_completion_handler.test | RUN | 0.736674 | 3.449693 | 3.365398 | 0.001947 | 0.001852 | 0.001935 |
| any_completion_handler_select.test | RUN | 0.780327 | 3.585881 | 3.565810 | 0.001565 | 0.002104 | 0.001882 |
| any_io_executor.test | RUN | 0.785821 | 4.052162 | 4.046536 | 0.002182 | 0.002330 | 0.002181 |
| any_io_executor_select.test | RUN | 0.804495 | 4.041863 | 4.172532 | 0.002082 | 0.004939 | 0.002474 |
| append.test | RUN | 0.633444 | 3.203096 | 3.024141 | 0.001838 | 0.001996 | 0.001650 |
| append_select.test | RUN | 0.642480 | 3.344640 | 2.873222 | 0.001592 | 0.001805 | 0.001990 |
| as_tuple.test | RUN | 0.801252 | 3.950032 | 4.213437 | 0.001766 | 0.002046 | 0.002158 |
| as_tuple_select.test | RUN | 0.812952 | 3.932097 | 4.175037 | 0.001689 | 0.001770 | 0.001790 |
| associated_allocator.test | LINK | 0.174486 | 0.350230 | 0.450656 | — | — | — |
| associated_allocator_select.test | LINK | 0.176327 | 0.335967 | 0.442995 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.193381 | 0.361235 | 0.484177 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.179845 | 0.365807 | 0.484938 | — | — | — |
| associated_executor.test | LINK | 0.274152 | 0.635344 | 0.808151 | — | — | — |
| associated_executor_select.test | LINK | 0.274284 | 0.648192 | 0.830472 | — | — | — |
| associated_immediate_executor.test | LINK | 0.253486 | 0.597620 | 0.750229 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.256380 | 0.606379 | 0.733609 | — | — | — |
| associator.test | LINK | 0.142227 | 0.285292 | 0.386062 | — | — | — |
| associator_select.test | LINK | 0.142760 | 0.284407 | 0.384425 | — | — | — |
| awaitable.test | LINK | 0.142191 | 0.293394 | 0.352083 | — | — | — |
| awaitable_select.test | LINK | 0.150497 | 0.282699 | 0.379814 | — | — | — |
| basic_datagram_socket.test | LINK | 0.430389 | 0.912618 | 1.474832 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.439253 | 0.949406 | 1.522135 | — | — | — |
| basic_deadline_timer.test | LINK | 0.502618 | 1.075642 | 1.723780 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.509752 | 1.108823 | 1.716771 | — | — | — |
| basic_file.test | LINK | 0.145109 | 0.288878 | 0.373612 | — | — | — |
| basic_file_select.test | LINK | 0.146167 | 0.296061 | 0.400467 | — | — | — |
| basic_random_access_file.test | LINK | 0.144014 | 0.287371 | 0.367974 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.144883 | 0.280722 | 0.402399 | — | — | — |
| basic_raw_socket.test | LINK | 0.428838 | 0.913262 | 1.529823 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.433991 | 0.929119 | 1.490827 | — | — | — |
| basic_readable_pipe.test | LINK | 0.411001 | 0.909822 | 1.293346 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.430172 | 0.949262 | 1.582632 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.432361 | 0.925303 | 1.464265 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.440203 | 0.925392 | 1.525342 | — | — | — |
| basic_signal_set.test | LINK | 0.395743 | 0.855771 | 1.184443 | — | — | — |
| basic_signal_set_select.test | LINK | 0.414520 | 0.902596 | 1.441186 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.431985 | 0.891965 | 1.518361 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.440617 | 0.919536 | 1.548019 | — | — | — |
| basic_stream_file.test | LINK | 0.142429 | 0.293467 | 0.392651 | — | — | — |
| basic_stream_file_select.test | LINK | 0.143731 | 0.296951 | 0.394245 | — | — | — |
| basic_stream_socket.test | LINK | 0.423215 | 0.917404 | 1.504225 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.431174 | 0.923794 | 1.538392 | — | — | — |
| basic_streambuf.test | LINK | 0.218647 | 0.427271 | 0.572203 | — | — | — |
| basic_streambuf_select.test | LINK | 0.220245 | 0.437609 | 0.575366 | — | — | — |
| basic_waitable_timer.test | LINK | 0.409163 | 0.863313 | 1.398601 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.409932 | 0.882517 | 1.431757 | — | — | — |
| basic_writable_pipe.test | LINK | 0.410027 | 0.894095 | 1.309459 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.428887 | 0.934205 | 1.575523 | — | — | — |
| bind_allocator.test | RUN | 0.673909 | 3.298307 | 3.347979 | 0.002182 | 0.002237 | 0.002038 |
| bind_allocator_select.test | RUN | 0.680597 | 3.336842 | 3.325625 | 0.001444 | 0.002274 | 0.002080 |
| bind_cancellation_slot.test | RUN | 0.677382 | 3.328826 | 3.369055 | 0.001540 | 0.001510 | 0.001551 |
| bind_cancellation_slot_select.test | RUN | 0.692781 | 3.330055 | 3.192625 | 0.001353 | 0.001551 | 0.001530 |
| bind_executor.test | RUN | 0.455386 | 2.329092 | 2.081465 | 0.002140 | 0.002185 | 0.002181 |
| bind_executor_select.test | RUN | 0.469337 | 2.353214 | 2.060447 | 0.001831 | 0.002050 | 0.002060 |
| bind_immediate_executor.test | RUN | 0.348510 | 1.917998 | 1.290948 | 0.001344 | 0.001500 | 0.001441 |
| bind_immediate_executor_select.test | RUN | 0.360474 | 1.902956 | 1.416003 | 0.001190 | 0.001497 | 0.001453 |
| buffer.test | RUN | 0.231151 | 0.805708 | 0.803112 | 0.001316 | 0.001516 | 0.001424 |
| buffer_select.test | RUN | 0.229710 | 0.821093 | 0.803112 | 0.001086 | 0.001448 | 0.001444 |
| buffer_registration.test | LINK | 0.174537 | 0.419996 | 0.478461 | — | — | — |
| buffer_registration_select.test | LINK | 0.173407 | 0.415579 | 0.490792 | — | — | — |
| buffered_read_stream.test | RUN | 0.748405 | 5.246606 | 4.849508 | 0.001694 | 0.002329 | 0.002518 |
| buffered_read_stream_select.test | RUN | 0.767801 | 5.300512 | 5.098232 | 0.001646 | 0.002270 | 0.002128 |
| buffered_stream.test | RUN | 1.203591 | 8.088438 | 8.176036 | 0.002370 | 0.002389 | 0.002218 |
| buffered_stream_select.test | RUN | 1.251958 | 8.187046 | 7.864338 | 0.002100 | 0.002350 | 0.002276 |
| buffered_write_stream.test | RUN | 1.293515 | 6.968550 | 6.879460 | 0.002084 | 0.002451 | 0.002312 |
| buffered_write_stream_select.test | RUN | 1.304801 | 6.969599 | 6.547458 | 0.001940 | 0.002442 | 0.002324 |
| buffers_iterator.test | RUN | 0.353339 | 0.671605 | 1.082653 | 0.001758 | 0.001779 | 0.001618 |
| buffers_iterator_select.test | RUN | 0.352553 | 0.661851 | 1.089177 | 0.001418 | 0.001763 | 0.001662 |
| cancel_after.test | RUN | 1.034545 | 5.390766 | 5.054834 | 0.003798 | 0.004104 | 0.004077 |
| cancel_after_select.test | RUN | 1.038671 | 5.402878 | 4.997537 | 0.002854 | 0.004352 | 0.004065 |
| cancel_at.test | RUN | 1.030194 | 4.817046 | 4.701153 | 0.003564 | 0.003498 | 0.003709 |
| cancel_at_select.test | RUN | 1.034699 | 4.757030 | 4.695718 | 0.002980 | 0.003350 | 0.003577 |
| cancellation_signal.test | LINK | 0.184467 | 0.245311 | 0.310743 | — | — | — |
| cancellation_signal_select.test | LINK | 0.188559 | 0.249532 | 0.307610 | — | — | — |
| cancellation_state.test | LINK | 0.183317 | 0.249821 | 0.317742 | — | — | — |
| cancellation_state_select.test | LINK | 0.190535 | 0.252992 | 0.349139 | — | — | — |
| cancellation_type.test | LINK | 0.143652 | 0.198743 | 0.395309 | — | — | — |
| cancellation_type_select.test | LINK | 0.144062 | 0.200717 | 0.393567 | — | — | — |
| co_composed.test | RUN | 0.140856 | 0.196652 | 0.382314 | 0.001546 | 0.001421 | 0.001728 |
| co_composed_select.test | RUN | 0.145664 | 0.289885 | 0.390767 | 0.001520 | 0.001708 | 0.001744 |
| co_spawn.test | LINK | 0.142402 | 0.283659 | 0.389959 | — | — | — |
| co_spawn_select.test | LINK | 0.144966 | 0.287046 | 0.394774 | — | — | — |
| completion_condition.test | LINK | 0.182171 | 0.439690 | 0.521908 | — | — | — |
| completion_condition_select.test | LINK | 0.184533 | 0.437827 | 0.513766 | — | — | — |
| compose.test | RUN | 0.829196 | 4.163403 | 4.110099 | 0.002134 | 0.001985 | 0.002178 |
| compose_select.test | RUN | 0.849957 | 4.161417 | 4.102578 | 0.002202 | 0.002415 | 0.001786 |
| composed.test | RUN | 0.821645 | 4.166803 | 4.069698 | 0.001630 | 0.002115 | 0.002007 |
| composed_select.test | RUN | 0.845626 | 4.059311 | 4.025182 | 0.001888 | 0.002079 | 0.001881 |
| config.test | RUN | 0.463733 | 2.661663 | 1.758996 | 0.001762 | 0.001844 | 0.001854 |
| config_select.test | RUN | 0.504800 | 2.666488 | 2.098731 | 0.002010 | 0.001550 | 0.001828 |
| connect.test | LINK | 1.442065 | 8.823577 | 8.406203 | — | — | — |
| connect_select.test | LINK | 1.470248 | 8.807763 | 8.514828 | — | — | — |
| connect_pipe.test | RUN | 0.711662 | 3.326248 | 3.105525 | 0.001901 | 0.002016 | 0.001887 |
| connect_pipe_select.test | RUN | 0.730122 | 3.441832 | 3.370722 | 0.001618 | 0.001855 | 0.001890 |
| consign.test | RUN | 0.615760 | 3.326835 | 2.788245 | 0.001858 | 0.001742 | 0.001875 |
| consign_select.test | RUN | 0.620182 | 3.401560 | 2.764006 | 0.002032 | 0.002054 | 0.001639 |
| coroutine.test | LINK | 0.156364 | 0.336467 | 0.405292 | — | — | — |
| coroutine_select.test | LINK | 0.153111 | 0.335946 | 0.434515 | — | — | — |
| deadline_timer.test | RUN | 0.890537 | 4.345098 | 4.117440 | 0.003097 | 0.003437 | 0.003673 |
| deadline_timer_select.test | RUN | 0.912493 | 4.312560 | 4.122035 | 0.002790 | 0.003285 | 0.003278 |
| deferred.test | RUN | 0.166339 | 0.307914 | 0.433101 | 0.001602 | 0.001827 | 0.001731 |
| deferred_select.test | RUN | 0.169291 | 0.309750 | 0.434192 | 0.001798 | 0.001880 | 0.001658 |
| detached.test | LINK | 0.178091 | 0.347063 | 0.488792 | — | — | — |
| detached_select.test | LINK | 0.176521 | 0.346729 | 0.484832 | — | — | — |
| disposition.test | RUN | 0.170426 | 0.820901 | 0.865243 | 0.001378 | 0.001786 | 0.001852 |
| disposition_select.test | RUN | 0.167746 | 0.822508 | 0.865569 | 0.001384 | 0.002058 | 0.001830 |
| error.test | RUN | 0.154381 | 0.811484 | 0.772378 | 0.001302 | 0.001811 | 0.001730 |
| error_select.test | RUN | 0.153397 | 0.825153 | 0.725927 | 0.001372 | 0.001916 | 0.001794 |
| file_base.test | LINK | 0.192322 | 0.663709 | 0.776037 | — | — | — |
| file_base_select.test | LINK | 0.192027 | 0.664473 | 0.609295 | — | — | — |
| fwd_first.test | LINK | 0.424911 | 1.074601 | 1.439916 | — | — | — |
| fwd_last.test | LINK | 0.428825 | 0.992497 | 1.447762 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.166629 | 0.396870 | 0.523176 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.167554 | 0.407259 | 0.519617 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.645732 | 3.444112 | 2.840485 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.631612 | 3.531343 | 2.792935 | — | — | — |
| generic_raw_protocol.test | LINK | 0.644885 | 3.428566 | 2.917085 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.636791 | 3.490096 | 2.848965 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.564725 | 2.867321 | 2.392567 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.556774 | 2.954319 | 2.409237 | — | — | — |
| generic_stream_protocol.test | LINK | 0.600110 | 3.116074 | 2.622063 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.599496 | 3.208877 | 2.605643 | — | — | — |
| high_resolution_timer.test | LINK | 0.281309 | 0.582111 | 0.801870 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.303078 | 0.608175 | 0.816778 | — | — | — |
| immediate.test | LINK | 0.195519 | 0.445985 | 0.498292 | — | — | — |
| immediate_select.test | LINK | 0.196227 | 0.451419 | 0.518785 | — | — | — |
| inline_executor.test | RUN | 0.232535 | 0.680728 | 0.745147 | 0.001354 | 0.001441 | 0.001408 |
| inline_executor_select.test | RUN | 0.230492 | 0.675831 | 0.762949 | 0.001346 | 0.001699 | 0.001345 |
| inline_or_executor.test | RUN | 0.380163 | 2.014762 | 1.429127 | 0.001434 | 0.001488 | 0.001442 |
| inline_or_executor_select.test | RUN | 0.383074 | 2.054334 | 1.567898 | 0.001411 | 0.001502 | 0.001359 |
| io_context.test | RUN | 0.541899 | 3.033169 | 2.479598 | 0.002257 | 0.002380 | 0.002274 |
| io_context_select.test | RUN | 0.548637 | 3.009577 | 2.451470 | 0.002132 | 0.002203 | 0.002186 |
| io_context_strand.test | RUN | 0.499077 | 2.563250 | 2.217159 | 0.002213 | 0.002227 | 0.002185 |
| io_context_strand_select.test | RUN | 0.504326 | 2.547578 | 2.174061 | 0.002122 | 0.002108 | 0.002179 |
| ip_address.test | LINK | 0.195536 | 0.601895 | 0.601927 | — | — | — |
| ip_address_select.test | LINK | 0.197560 | 0.601226 | 0.603615 | — | — | — |
| ip_address_v4.test | LINK | 0.201546 | 0.646148 | 0.683009 | — | — | — |
| ip_address_v4_select.test | LINK | 0.201311 | 0.641942 | 0.675958 | — | — | — |
| ip_address_v6.test | LINK | 0.251271 | 0.816800 | 0.839112 | — | — | — |
| ip_address_v6_select.test | LINK | 0.250479 | 0.807829 | 0.830185 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.176628 | 0.403433 | 0.536647 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.180619 | 0.395243 | 0.543156 | — | — | — |
| ip_basic_resolver.test | LINK | 0.295162 | 0.574231 | 0.846672 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.285881 | 0.591298 | 0.869717 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.102306 | 0.193401 | 0.274722 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.101924 | 0.192878 | 0.351574 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.177890 | 0.390541 | 0.918682 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.176159 | 0.386420 | 0.938346 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.170570 | 0.376429 | 0.906471 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.168593 | 0.371875 | 0.871658 | — | — | — |
| ip_host_name.test | RUN | 0.178969 | 0.501042 | 1.001065 | 0.001378 | 0.001326 | 0.001882 |
| ip_host_name_select.test | RUN | 0.176403 | 0.498094 | 1.015638 | 0.001374 | 0.001345 | 0.001836 |
| ip_icmp.test | RUN | 0.789566 | 6.103549 | 6.171816 | 0.001449 | 0.001875 | 0.001870 |
| ip_icmp_select.test | RUN | 0.783716 | 6.419294 | 5.924221 | 0.001348 | 0.001891 | 0.001628 |
| ip_multicast.test | RUN | 0.471272 | 3.400196 | 3.438161 | 0.001528 | 0.001987 | 0.001800 |
| ip_multicast_select.test | RUN | 0.482770 | 3.376005 | 3.437309 | 0.001518 | 0.001870 | 0.001856 |
| ip_resolver_query_base.test | LINK | 0.115657 | 0.307246 | 0.395511 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.115859 | 0.302902 | 0.411737 | — | — | — |
| ip_tcp.test | RUN | 1.164950 | 9.851041 | 9.120545 | 0.002032 | 0.002730 | 0.002746 |
| ip_tcp_select.test | RUN | 1.157634 | 10.235558 | 8.865118 | 0.001832 | 0.002643 | 0.002407 |
| ip_udp.test | RUN | 0.849639 | 7.079068 | 6.328248 | 0.001556 | 0.002000 | 0.002109 |
| ip_udp_select.test | RUN | 0.828084 | 7.237070 | 6.155442 | 0.001489 | 0.001962 | 0.001685 |
| ip_unicast.test | RUN | 0.432570 | 3.092534 | 3.044711 | 0.001501 | 0.001912 | 0.001972 |
| ip_unicast_select.test | RUN | 0.440357 | 3.199894 | 3.009230 | 0.001373 | 0.001928 | 0.001739 |
| ip_v6_only.test | RUN | 0.446603 | 3.233694 | 3.108929 | 0.001546 | 0.002036 | 0.001668 |
| ip_v6_only_select.test | RUN | 0.454906 | 3.273337 | 3.040567 | 0.001358 | 0.001604 | 0.001770 |
| is_read_buffered.test | RUN | 0.317200 | 1.044022 | 1.689447 | 0.001417 | 0.001700 | 0.001730 |
| is_read_buffered_select.test | RUN | 0.322980 | 1.024341 | 1.711011 | 0.001269 | 0.001821 | 0.001685 |
| is_write_buffered.test | RUN | 0.319061 | 1.002713 | 1.639859 | 0.001428 | 0.001486 | 0.001745 |
| is_write_buffered_select.test | RUN | 0.324704 | 1.024441 | 1.719409 | 0.001292 | 0.001698 | 0.001840 |
| local_basic_endpoint.test | LINK | 0.166590 | 0.571741 | 0.903731 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.167712 | 0.569878 | 0.911625 | — | — | — |
| local_connect_pair.test | LINK | 0.409884 | 3.179842 | 2.920742 | — | — | — |
| local_connect_pair_select.test | LINK | 0.417120 | 3.147293 | 2.870082 | — | — | — |
| local_datagram_protocol.test | LINK | 0.661838 | 4.163908 | 4.002314 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.707093 | 4.179240 | 3.924668 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.841449 | 4.002372 | 3.959345 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.844180 | 4.092626 | 3.910016 | — | — | — |
| local_stream_protocol.test | LINK | 0.777289 | 3.807368 | 3.739250 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.789383 | 3.823771 | 3.657267 | — | — | — |
| placeholders.test | LINK | 0.160656 | 0.312645 | 0.421253 | — | — | — |
| placeholders_select.test | LINK | 0.161731 | 0.316835 | 0.427141 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.414897 | 0.821439 | 1.257864 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.426242 | 0.840048 | 1.504242 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.417032 | 0.813465 | 1.273467 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.440308 | 0.882000 | 1.540255 | — | — | — |
| posix_descriptor_base.test | LINK | 0.175006 | 0.336117 | 0.389294 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.174185 | 0.337048 | 0.392204 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.794499 | 3.862868 | 3.686483 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.806597 | 3.962652 | 3.803230 | — | — | — |
| prepend.test | RUN | 0.626907 | 3.130645 | 2.957493 | 0.001899 | 0.001774 | 0.001944 |
| prepend_select.test | RUN | 0.644752 | 3.193742 | 2.966358 | 0.001772 | 0.001886 | 0.001728 |
| random_access_file.test | LINK | 0.375296 | 0.739197 | 0.988202 | — | — | — |
| random_access_file_select.test | LINK | 0.387994 | 0.811340 | 1.267077 | — | — | — |
| read.test | RUN | 3.014841 | 20.019343 | 17.082906 | 0.002682 | 0.002235 | 0.002415 |
| read_select.test | RUN | 3.029343 | 19.898960 | 17.030693 | 0.002464 | 0.002377 | 0.002504 |
| read_at.test | RUN | 2.910614 | 28.429001 | 23.422383 | 0.002876 | 0.003123 | 0.002687 |
| read_at_select.test | RUN | 2.937116 | 28.053812 | 23.919895 | 0.003087 | 0.002815 | 0.002744 |
| read_until.test | RUN | 1.317132 | 7.433374 | 6.003126 | 0.001678 | 0.002133 | 0.001926 |
| read_until_select.test | RUN | 1.345558 | 7.519680 | 6.139479 | 0.001768 | 0.002024 | 0.002124 |
| readable_pipe.test | LINK | 0.667900 | 3.227052 | 2.776983 | — | — | — |
| readable_pipe_select.test | LINK | 0.670132 | 3.377797 | 3.041675 | — | — | — |
| recycling_allocator.test | RUN | 0.209173 | 0.498975 | 0.630321 | 0.001659 | 0.001579 | 0.001852 |
| recycling_allocator_select.test | RUN | 0.207814 | 0.497250 | 0.625311 | 0.001646 | 0.001786 | 0.001890 |
| redirect_disposition.test | LINK | 0.846495 | 4.490601 | 4.515023 | — | — | — |
| redirect_disposition_select.test | LINK | 0.858732 | 4.479004 | 4.469814 | — | — | — |
| redirect_error.test | LINK | 0.761050 | 3.754477 | 3.877081 | — | — | — |
| redirect_error_select.test | LINK | 0.778099 | 3.731578 | 3.961396 | — | — | — |
| registered_buffer.test | LINK | 0.206929 | 0.398171 | 0.549818 | — | — | — |
| registered_buffer_select.test | LINK | 0.205432 | 0.407932 | 0.552189 | — | — | — |
| signal_set.test | RUN | 0.614268 | 3.135013 | 2.726191 | 0.001799 | 0.001932 | 0.001796 |
| signal_set_select.test | RUN | 0.636844 | 3.280501 | 3.023416 | 0.001642 | 0.001906 | 0.001674 |
| signal_set_base.test | LINK | 0.175327 | 0.322685 | 0.425702 | — | — | — |
| signal_set_base_select.test | LINK | 0.176502 | 0.327931 | 0.420144 | — | — | — |
| socket_base.test | RUN | 0.813914 | 5.009707 | 4.216314 | 0.001874 | 0.002092 | 0.001830 |
| socket_base_select.test | RUN | 0.827808 | 4.852140 | 4.168931 | 0.001703 | 0.002070 | 0.001792 |
| spawn.test | RUN | 1.276662 | 7.685075 | 7.010685 | 0.001946 | 0.001975 | 0.002215 |
| spawn_select.test | RUN | 1.303801 | 7.593526 | 6.993198 | 0.002026 | 0.002114 | 0.002238 |
| static_thread_pool.test | RUN | 0.367675 | 0.748917 | 0.995591 | 0.001678 | 0.001629 | 0.001588 |
| static_thread_pool_select.test | RUN | 0.381926 | 0.811341 | 1.275345 | 0.001308 | 0.001852 | 0.001614 |
| steady_timer.test | LINK | 0.399820 | 0.885523 | 1.377255 | — | — | — |
| steady_timer_select.test | LINK | 0.406628 | 0.878677 | 1.401117 | — | — | — |
| strand.test | RUN | 0.845126 | 4.245643 | 4.178320 | 0.002325 | 0.002626 | 0.002383 |
| strand_select.test | RUN | 0.861331 | 4.212603 | 4.179294 | 0.002351 | 0.002536 | 0.002094 |
| stream_file.test | LINK | 0.368204 | 0.780101 | 1.031989 | — | — | — |
| stream_file_select.test | LINK | 0.398201 | 0.809777 | 1.283953 | — | — | — |
| streambuf.test | RUN | 0.165686 | 0.528895 | 0.692895 | 0.001360 | 0.001389 | 0.001613 |
| streambuf_select.test | RUN | 0.165642 | 0.470572 | 0.654010 | 0.001327 | 0.001361 | 0.001307 |
| system_timer.test | LINK | 0.529604 | 2.776396 | 2.415357 | — | — | — |
| system_timer_select.test | LINK | 0.535980 | 2.722302 | 2.372551 | — | — | — |
| system_context.test | LINK | 0.244023 | 0.491239 | 0.584067 | — | — | — |
| system_context_select.test | LINK | 0.255158 | 0.529532 | 0.726750 | — | — | — |
| system_executor.test | LINK | 0.324796 | 1.561765 | 1.111048 | — | — | — |
| system_executor_select.test | LINK | 0.330960 | 1.535240 | 1.259429 | — | — | — |
| this_coro.test | LINK | 0.104676 | 0.208799 | 0.227821 | — | — | — |
| this_coro_select.test | LINK | 0.099905 | 0.194180 | 0.234299 | — | — | — |
| thread_pool.test | RUN | 0.378997 | 2.057635 | 1.456207 | 0.002578 | 0.003254 | 0.002477 |
| thread_pool_select.test | RUN | 0.385931 | 2.141313 | 1.565118 | 0.002716 | 0.003066 | 0.002442 |
| time_traits.test | LINK | 0.216313 | 0.581145 | 0.473972 | — | — | — |
| time_traits_select.test | LINK | 0.219109 | 0.576244 | 0.470073 | — | — | — |
| ts_buffer.test | LINK | 0.208269 | 0.642821 | 0.506906 | — | — | — |
| ts_buffer_select.test | LINK | 0.208547 | 0.639928 | 0.535366 | — | — | — |
| ts_executor.test | LINK | 0.285609 | 0.887736 | 1.199931 | — | — | — |
| ts_executor_select.test | LINK | 0.299645 | 0.966108 | 1.614215 | — | — | — |
| ts_internet.test | LINK | 0.327844 | 0.989594 | 1.643562 | — | — | — |
| ts_internet_select.test | LINK | 0.329057 | 1.024046 | 1.668753 | — | — | — |
| ts_io_context.test | LINK | 0.254825 | 0.770127 | 0.986504 | — | — | — |
| ts_io_context_select.test | LINK | 0.264357 | 0.791718 | 1.265827 | — | — | — |
| ts_net.test | LINK | 0.373269 | 1.190370 | 2.019639 | — | — | — |
| ts_net_select.test | LINK | 0.377324 | 1.210181 | 2.053865 | — | — | — |
| ts_netfwd.test | LINK | 0.375457 | 1.177032 | 2.035353 | — | — | — |
| ts_netfwd_select.test | LINK | 0.376008 | 1.228565 | 2.060292 | — | — | — |
| ts_socket.test | LINK | 0.309459 | 0.912245 | 1.538567 | — | — | — |
| ts_socket_select.test | LINK | 0.309568 | 0.975611 | 1.577183 | — | — | — |
| ts_timer.test | LINK | 0.268030 | 0.854251 | 1.374535 | — | — | — |
| ts_timer_select.test | LINK | 0.273631 | 0.865747 | 1.346383 | — | — | — |
| use_awaitable.test | LINK | 0.097442 | 0.293201 | 0.402991 | — | — | — |
| use_awaitable_select.test | LINK | 0.098231 | 0.278679 | 0.372340 | — | — | — |
| wait_traits.test | LINK | 0.098535 | 0.275662 | 0.360661 | — | — | — |
| wait_traits_select.test | LINK | 0.099835 | 0.279366 | 0.356341 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.098490 | 0.288636 | 0.367108 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.097691 | 0.280195 | 0.356615 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.099437 | 0.286484 | 0.390027 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.098712 | 0.284790 | 0.393543 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.098977 | 0.288642 | 0.380740 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.097850 | 0.283377 | 0.387972 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.097632 | 0.287221 | 0.368755 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.098938 | 0.281011 | 0.355805 | — | — | — |
| windows_object_handle.test | LINK | 0.356610 | 0.763104 | 0.989058 | — | — | — |
| windows_object_handle_select.test | LINK | 0.397432 | 0.814078 | 1.271541 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.396183 | 0.814574 | 1.095886 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.416093 | 0.860671 | 1.385072 | — | — | — |
| windows_random_access_handle.test | LINK | 0.373316 | 0.761962 | 0.999771 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.390888 | 0.807907 | 1.281610 | — | — | — |
| windows_stream_handle.test | LINK | 0.372639 | 0.776061 | 1.011742 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.394506 | 0.814862 | 1.288483 | — | — | — |
| writable_pipe.test | LINK | 0.655407 | 3.211850 | 3.011755 | — | — | — |
| writable_pipe_select.test | LINK | 0.681312 | 3.289160 | 3.255507 | — | — | — |
| write.test | RUN | 2.936624 | 16.509857 | 16.660788 | 0.002413 | 0.002378 | 0.002350 |
| write_select.test | RUN | 2.945750 | 16.640070 | 16.758694 | 0.002640 | 0.002612 | 0.002547 |
| write_at.test | RUN | 2.838201 | 24.047874 | 21.427631 | 0.002875 | 0.002670 | 0.002753 |
| write_at_select.test | RUN | 2.850412 | 23.810930 | 21.667129 | 0.002889 | 0.002448 | 0.002768 |
| any_executor.test | RUN | 1.022254 | 8.220373 | 6.442201 | 0.002454 | 0.002684 | 0.002180 |
| blocking.test | RUN | 2.008580 | 9.568723 | 13.717352 | 0.007313 | 0.006948 | 0.007474 |
| blocking_adaptation.test | RUN | 0.979557 | 4.093528 | 6.320467 | 0.003961 | 0.004120 | 0.004206 |
| context_as.test | RUN | 0.556406 | 2.910758 | 2.084316 | 0.001944 | 0.002134 | 0.001878 |
| executor.test | RUN | 0.149588 | 0.299332 | 0.411466 | 0.001567 | 0.001844 | 0.001841 |
| inline_exception_handling.test | RUN | 1.807790 | 9.033084 | 13.426841 | 0.005087 | 0.005107 | 0.005153 |
| invocable_archetype.test | RUN | 0.140811 | 0.300268 | 0.402767 | 0.001659 | 0.001810 | 0.001789 |
| mapping.test | RUN | 1.968533 | 8.944710 | 13.877362 | 0.005250 | 0.005257 | 0.005275 |
| outstanding_work.test | RUN | 0.960946 | 3.834131 | 6.099379 | 0.004098 | 0.004133 | 0.004180 |
| prefer_only.test | RUN | 0.319782 | 1.582979 | 1.392283 | 0.001826 | 0.001897 | 0.001837 |
| relationship.test | RUN | 0.780008 | 3.688158 | 5.300926 | 0.002856 | 0.004037 | 0.003021 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.995×, 0.990× | 1.002× |
| clang | 0.984× | 0.986×, 0.982× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001634s | 0.001608s | 0.001598s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001614s | 0.001587s | 0.001616s | byte equality observed |
| any_completion_handler.test | 9 | 0.001280s | 0.001263s | 0.001237s | byte equality observed |
| any_completion_handler_select.test | 9 | 0.001275s | 0.001228s | 0.001240s | byte equality observed |
| any_io_executor.test | 4 | 0.001576s | 0.001549s | 0.001595s | byte equality observed |
| any_io_executor_select.test | 4 | 0.001584s | 0.001559s | 0.001606s | byte equality observed |
| append.test | 8 | 0.001210s | 0.001176s | 0.001179s | byte equality observed |
| append_select.test | 10 | 0.001189s | 0.001198s | 0.001167s | byte equality observed |
| as_tuple.test | 8 | 0.001286s | 0.001291s | 0.001258s | byte equality observed |
| as_tuple_select.test | 10 | 0.001230s | 0.001194s | 0.001169s | byte equality observed |
| bind_allocator.test | 1 | 0.001698s | 0.001620s | 0.001626s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001465s | 0.001455s | 0.001357s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001215s | 0.001188s | 0.001184s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001064s | 0.001061s | 0.001024s | byte equality observed |
| bind_executor.test | 1 | 0.001680s | 0.001692s | 0.001657s | byte equality observed |
| bind_executor_select.test | 1 | 0.002002s | 0.001973s | 0.001937s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001058s | 0.001052s | 0.001036s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001045s | 0.001064s | 0.001034s | byte equality observed |
| buffer.test | 10 | 0.001053s | 0.001030s | 0.001014s | byte equality observed |
| buffer_select.test | 10 | 0.001009s | 0.001020s | 0.001004s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001350s | 0.001327s | 0.001340s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001288s | 0.001272s | 0.001305s | byte equality observed |
| buffered_stream.test | 10 | 0.001337s | 0.001282s | 0.001313s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001306s | 0.001284s | 0.001266s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001312s | 0.001340s | 0.001322s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001306s | 0.001296s | 0.001304s | byte equality observed |
| buffers_iterator.test | 10 | 0.001010s | 0.000981s | 0.000992s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000973s | 0.000978s | 0.000945s | byte equality observed |
| cancel_after.test | 1 | 0.003503s | 0.003527s | 0.003406s | byte equality observed |
| cancel_after_select.test | 1 | 0.002943s | 0.002880s | 0.002849s | byte equality observed |
| cancel_at.test | 1 | 0.003744s | 0.003609s | 0.003634s | byte equality observed |
| cancel_at_select.test | 1 | 0.003528s | 0.003557s | 0.003403s | byte equality observed |
| co_composed.test | 7 | 0.001017s | 0.001008s | 0.001030s | byte equality observed |
| co_composed_select.test | 8 | 0.000964s | 0.000969s | 0.000947s | byte equality observed |
| compose.test | 1 | 0.001724s | 0.001690s | 0.001723s | byte equality observed |
| compose_select.test | 1 | 0.001421s | 0.001416s | 0.001359s | byte equality observed |
| composed.test | 1 | 0.002035s | 0.002039s | 0.002031s | byte equality observed |
| composed_select.test | 1 | 0.001559s | 0.001676s | 0.001502s | byte equality observed |
| config.test | 10 | 0.001110s | 0.001099s | 0.001069s | byte equality observed |
| config_select.test | 10 | 0.001073s | 0.001092s | 0.001053s | byte equality observed |
| connect_pipe.test | 9 | 0.001097s | 0.001080s | 0.001106s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001096s | 0.001120s | 0.001072s | byte equality observed |
| consign.test | 10 | 0.001087s | 0.001099s | 0.001081s | byte equality observed |
| consign_select.test | 10 | 0.001032s | 0.001027s | 0.001009s | byte equality observed |
| deadline_timer.test | 1 | 0.002343s | 0.002319s | 0.002364s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002162s | 0.002133s | 0.002180s | byte equality observed |
| deferred.test | 10 | 0.000978s | 0.000984s | 0.000991s | byte equality observed |
| deferred_select.test | 10 | 0.000929s | 0.000930s | 0.000942s | byte equality observed |
| disposition.test | 10 | 0.000986s | 0.000970s | 0.000992s | byte equality observed |
| disposition_select.test | 10 | 0.000980s | 0.000984s | 0.000985s | byte equality observed |
| error.test | 10 | 0.000964s | 0.000962s | 0.000963s | byte equality observed |
| error_select.test | 10 | 0.000960s | 0.000968s | 0.000966s | byte equality observed |
| inline_executor.test | 10 | 0.000973s | 0.000981s | 0.000968s | byte equality observed |
| inline_executor_select.test | 10 | 0.000974s | 0.000975s | 0.000969s | byte equality observed |
| inline_or_executor.test | 10 | 0.000985s | 0.000982s | 0.000972s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000977s | 0.000975s | 0.000968s | byte equality observed |
| io_context.test | 1 | 0.001884s | 0.001941s | 0.001920s | byte equality observed |
| io_context_select.test | 1 | 0.002236s | 0.002208s | 0.002217s | byte equality observed |
| io_context_strand.test | 1 | 0.002261s | 0.002246s | 0.002254s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002008s | 0.001979s | 0.001989s | byte equality observed |
| ip_host_name.test | 10 | 0.000991s | 0.000985s | 0.000987s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000948s | 0.000944s | 0.000942s | byte equality observed |
| ip_icmp.test | 10 | 0.000976s | 0.000987s | 0.000958s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000974s | 0.001002s | 0.000959s | byte equality observed |
| ip_multicast.test | 10 | 0.001063s | 0.001076s | 0.001045s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001039s | 0.001089s | 0.001026s | byte equality observed |
| ip_tcp.test | 10 | 0.001460s | 0.001494s | 0.001433s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001388s | 0.001423s | 0.001367s | byte equality observed |
| ip_udp.test | 10 | 0.001088s | 0.001119s | 0.001055s | byte equality observed |
| ip_udp_select.test | 10 | 0.001068s | 0.001099s | 0.001041s | byte equality observed |
| ip_unicast.test | 10 | 0.001055s | 0.001102s | 0.001001s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001019s | 0.001085s | 0.000987s | byte equality observed |
| ip_v6_only.test | 10 | 0.001047s | 0.001106s | 0.001010s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001038s | 0.001074s | 0.000990s | byte equality observed |
| is_read_buffered.test | 10 | 0.001009s | 0.000984s | 0.000947s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001010s | 0.000979s | 0.000934s | byte equality observed |
| is_write_buffered.test | 10 | 0.001038s | 0.001010s | 0.000953s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001050s | 0.001011s | 0.000965s | byte equality observed |
| prepend.test | 10 | 0.001062s | 0.001061s | 0.001046s | byte equality observed |
| prepend_select.test | 10 | 0.001027s | 0.001033s | 0.001028s | byte equality observed |
| read.test | 10 | 0.001477s | 0.001456s | 0.001402s | byte equality observed |
| read_at.test | 10 | 0.001796s | 0.001841s | 0.001690s | byte equality observed |
| read_at_select.test | 10 | 0.001764s | 0.001854s | 0.001705s | byte equality observed |
| read_select.test | 10 | 0.001484s | 0.001434s | 0.001433s | byte equality observed |
| read_until.test | 10 | 0.001192s | 0.001185s | 0.001174s | byte equality observed |
| read_until_select.test | 10 | 0.001190s | 0.001185s | 0.001191s | byte equality observed |
| recycling_allocator.test | 10 | 0.001002s | 0.000995s | 0.001028s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001011s | 0.000974s | 0.000982s | byte equality observed |
| signal_set.test | 10 | 0.001053s | 0.001049s | 0.000984s | byte equality observed |
| signal_set_select.test | 10 | 0.001017s | 0.001045s | 0.001015s | byte equality observed |
| socket_base.test | 10 | 0.001135s | 0.001130s | 0.001131s | byte equality observed |
| socket_base_select.test | 10 | 0.001122s | 0.001128s | 0.001117s | byte equality observed |
| spawn.test | 10 | 0.001221s | 0.001218s | 0.001205s | byte equality observed |
| spawn_select.test | 10 | 0.001203s | 0.001183s | 0.001203s | byte equality observed |
| static_thread_pool.test | 10 | 0.000998s | 0.001003s | 0.001007s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000973s | 0.000989s | 0.001040s | byte equality observed |
| strand.test | 1 | 0.001952s | 0.001907s | 0.002006s | byte equality observed |
| strand_select.test | 1 | 0.001602s | 0.001609s | 0.001695s | byte equality observed |
| streambuf.test | 10 | 0.001054s | 0.001040s | 0.001035s | byte equality observed |
| streambuf_select.test | 10 | 0.001021s | 0.001000s | 0.001009s | byte equality observed |
| thread_pool.test | 10 | 0.002188s | 0.002182s | 0.002169s | byte equality observed |
| thread_pool_select.test | 10 | 0.002193s | 0.002155s | 0.002209s | byte equality observed |
| write.test | 10 | 0.001531s | 0.001471s | 0.001518s | byte equality observed |
| write_at.test | 10 | 0.001621s | 0.001597s | 0.001585s | byte equality observed |
| write_at_select.test | 10 | 0.001651s | 0.001547s | 0.001564s | byte equality observed |
| write_select.test | 10 | 0.001508s | 0.001455s | 0.001459s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
