# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.746122 | 3.772270 | 3.532424 | 0.002410 | 0.002282 | 0.002281 |
| any_completion_executor_select.test | RUN | 0.770283 | 3.709148 | 3.659044 | 0.002602 | 0.002305 | 0.002475 |
| any_completion_handler.test | RUN | 0.718073 | 3.333596 | 3.267093 | 0.001966 | 0.001938 | 0.001851 |
| any_completion_handler_select.test | RUN | 0.743202 | 3.437951 | 3.467666 | 0.001835 | 0.001462 | 0.001855 |
| any_io_executor.test | RUN | 0.759770 | 3.988255 | 3.783071 | 0.001766 | 0.002295 | 0.002412 |
| any_io_executor_select.test | RUN | 0.792123 | 3.934148 | 3.978940 | 0.002102 | 0.002570 | 0.002536 |
| append.test | RUN | 0.635360 | 3.104288 | 2.876823 | 0.001509 | 0.001938 | 0.001810 |
| append_select.test | RUN | 0.640883 | 3.160863 | 2.879314 | 0.001770 | 0.001910 | 0.001826 |
| as_tuple.test | RUN | 0.784879 | 3.773660 | 3.908854 | 0.001850 | 0.001527 | 0.001815 |
| as_tuple_select.test | RUN | 0.798194 | 3.785426 | 3.941594 | 0.001653 | 0.002042 | 0.001805 |
| associated_allocator.test | LINK | 0.171679 | 0.344177 | 0.480959 | — | — | — |
| associated_allocator_select.test | LINK | 0.182398 | 0.352450 | 0.473640 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.184902 | 0.377996 | 0.515745 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.185412 | 0.378167 | 0.527417 | — | — | — |
| associated_executor.test | LINK | 0.270266 | 0.655852 | 0.819949 | — | — | — |
| associated_executor_select.test | LINK | 0.270954 | 0.648879 | 0.789247 | — | — | — |
| associated_immediate_executor.test | LINK | 0.255220 | 0.591736 | 0.735934 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.256530 | 0.568472 | 0.708232 | — | — | — |
| associator.test | LINK | 0.143709 | 0.285002 | 0.391981 | — | — | — |
| associator_select.test | LINK | 0.139534 | 0.283010 | 0.356316 | — | — | — |
| awaitable.test | LINK | 0.142791 | 0.281870 | 0.356872 | — | — | — |
| awaitable_select.test | LINK | 0.146673 | 0.288115 | 0.366254 | — | — | — |
| basic_datagram_socket.test | LINK | 0.418470 | 0.880252 | 1.420640 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.427048 | 0.910068 | 1.473526 | — | — | — |
| basic_deadline_timer.test | LINK | 0.512485 | 1.048046 | 1.643728 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.515350 | 1.087122 | 1.684605 | — | — | — |
| basic_file.test | LINK | 0.145830 | 0.290063 | 0.371949 | — | — | — |
| basic_file_select.test | LINK | 0.141125 | 0.278750 | 0.386906 | — | — | — |
| basic_random_access_file.test | LINK | 0.145916 | 0.283480 | 0.351971 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.144604 | 0.281312 | 0.373482 | — | — | — |
| basic_raw_socket.test | LINK | 0.423959 | 0.885025 | 1.433356 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.433114 | 0.908066 | 1.465430 | — | — | — |
| basic_readable_pipe.test | LINK | 0.406003 | 0.866371 | 1.251305 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.429302 | 0.899278 | 1.518907 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.425263 | 0.886719 | 1.416513 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.442205 | 0.904586 | 1.467854 | — | — | — |
| basic_signal_set.test | LINK | 0.394132 | 0.827398 | 1.145896 | — | — | — |
| basic_signal_set_select.test | LINK | 0.419457 | 0.866189 | 1.378103 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.424765 | 0.890973 | 1.460684 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.443495 | 0.914892 | 1.485628 | — | — | — |
| basic_stream_file.test | LINK | 0.141947 | 0.278422 | 0.368677 | — | — | — |
| basic_stream_file_select.test | LINK | 0.140856 | 0.269139 | 0.369638 | — | — | — |
| basic_stream_socket.test | LINK | 0.425619 | 0.887760 | 1.420600 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.437215 | 0.910292 | 1.479345 | — | — | — |
| basic_streambuf.test | LINK | 0.214832 | 0.412195 | 0.540226 | — | — | — |
| basic_streambuf_select.test | LINK | 0.218535 | 0.414009 | 0.551958 | — | — | — |
| basic_waitable_timer.test | LINK | 0.402113 | 0.822328 | 1.336625 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.407575 | 0.855327 | 1.380472 | — | — | — |
| basic_writable_pipe.test | LINK | 0.405036 | 0.850639 | 1.264145 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.429789 | 0.885567 | 1.522715 | — | — | — |
| bind_allocator.test | RUN | 0.665877 | 3.208542 | 3.187702 | 0.002334 | 0.002144 | 0.001815 |
| bind_allocator_select.test | RUN | 0.679261 | 3.272262 | 3.130682 | 0.002028 | 0.001860 | 0.001861 |
| bind_cancellation_slot.test | RUN | 0.675732 | 3.265256 | 3.181820 | 0.001303 | 0.001532 | 0.001400 |
| bind_cancellation_slot_select.test | RUN | 0.674847 | 3.221516 | 3.003729 | 0.001429 | 0.001425 | 0.001348 |
| bind_executor.test | RUN | 0.460174 | 2.251281 | 1.923416 | 0.002154 | 0.002086 | 0.002048 |
| bind_executor_select.test | RUN | 0.461390 | 2.271921 | 1.939678 | 0.001896 | 0.001886 | 0.001888 |
| bind_immediate_executor.test | RUN | 0.349951 | 1.863191 | 1.223892 | 0.001381 | 0.001472 | 0.001324 |
| bind_immediate_executor_select.test | RUN | 0.357724 | 1.811630 | 1.364119 | 0.001369 | 0.001378 | 0.001316 |
| buffer.test | RUN | 0.234404 | 0.789451 | 0.769753 | 0.001325 | 0.001401 | 0.001312 |
| buffer_select.test | RUN | 0.232953 | 0.771812 | 0.769993 | 0.001319 | 0.001257 | 0.001317 |
| buffer_registration.test | LINK | 0.175637 | 0.396002 | 0.456822 | — | — | — |
| buffer_registration_select.test | LINK | 0.182265 | 0.401360 | 0.459516 | — | — | — |
| buffered_read_stream.test | RUN | 0.755746 | 4.912302 | 4.491579 | 0.001723 | 0.002096 | 0.002378 |
| buffered_read_stream_select.test | RUN | 0.760419 | 5.080524 | 4.756640 | 0.001726 | 0.002398 | 0.002240 |
| buffered_stream.test | RUN | 1.223515 | 7.648546 | 7.790061 | 0.002508 | 0.002319 | 0.002338 |
| buffered_stream_select.test | RUN | 1.241551 | 7.716018 | 7.517048 | 0.002194 | 0.002267 | 0.002290 |
| buffered_write_stream.test | RUN | 1.296820 | 6.610943 | 6.607525 | 0.002048 | 0.002396 | 0.002164 |
| buffered_write_stream_select.test | RUN | 1.302953 | 6.737238 | 6.355409 | 0.002070 | 0.002360 | 0.002294 |
| buffers_iterator.test | RUN | 0.361258 | 0.639927 | 1.070947 | 0.001603 | 0.001686 | 0.001731 |
| buffers_iterator_select.test | RUN | 0.347944 | 0.636810 | 1.082693 | 0.001623 | 0.001774 | 0.001735 |
| cancel_after.test | RUN | 1.025614 | 5.201578 | 4.928916 | 0.003713 | 0.003796 | 0.003789 |
| cancel_after_select.test | RUN | 1.028936 | 5.164811 | 4.867885 | 0.003087 | 0.003390 | 0.003811 |
| cancel_at.test | RUN | 1.025528 | 4.658079 | 4.642484 | 0.003076 | 0.003404 | 0.003303 |
| cancel_at_select.test | RUN | 1.034574 | 4.528523 | 4.601812 | 0.003358 | 0.003268 | 0.003238 |
| cancellation_signal.test | LINK | 0.177153 | 0.239308 | 0.294120 | — | — | — |
| cancellation_signal_select.test | LINK | 0.181560 | 0.244977 | 0.293858 | — | — | — |
| cancellation_state.test | LINK | 0.185617 | 0.245987 | 0.428319 | — | — | — |
| cancellation_state_select.test | LINK | 0.188130 | 0.241695 | 0.469820 | — | — | — |
| cancellation_type.test | LINK | 0.144241 | 0.195362 | 0.368358 | — | — | — |
| cancellation_type_select.test | LINK | 0.142890 | 0.191422 | 0.377365 | — | — | — |
| co_composed.test | RUN | 0.141851 | 0.193446 | 0.362497 | 0.001531 | 0.001330 | 0.001668 |
| co_composed_select.test | RUN | 0.147733 | 0.238662 | 0.372658 | 0.001659 | 0.001592 | 0.001644 |
| co_spawn.test | LINK | 0.143583 | 0.263984 | 0.375764 | — | — | — |
| co_spawn_select.test | LINK | 0.143940 | 0.209704 | 0.360506 | — | — | — |
| completion_condition.test | LINK | 0.186760 | 0.420429 | 0.505542 | — | — | — |
| completion_condition_select.test | LINK | 0.191818 | 0.422439 | 0.516607 | — | — | — |
| compose.test | RUN | 0.831963 | 4.037204 | 3.982552 | 0.002148 | 0.002371 | 0.002204 |
| compose_select.test | RUN | 0.837566 | 3.988084 | 4.005197 | 0.002101 | 0.002178 | 0.001811 |
| composed.test | RUN | 0.822794 | 3.914130 | 3.855798 | 0.001825 | 0.001607 | 0.001876 |
| composed_select.test | RUN | 0.837072 | 3.866821 | 3.824438 | 0.001836 | 0.001921 | 0.001768 |
| config.test | RUN | 0.469359 | 2.511421 | 1.691605 | 0.001789 | 0.001462 | 0.001796 |
| config_select.test | RUN | 0.517525 | 2.611732 | 1.965725 | 0.001950 | 0.001746 | 0.001741 |
| connect.test | LINK | 1.387019 | 8.276309 | 8.082905 | — | — | — |
| connect_select.test | LINK | 1.441649 | 8.282571 | 8.073773 | — | — | — |
| connect_pipe.test | RUN | 0.704329 | 3.221072 | 3.077430 | 0.001908 | 0.001948 | 0.001857 |
| connect_pipe_select.test | RUN | 0.715939 | 3.365869 | 3.304952 | 0.001863 | 0.001924 | 0.001956 |
| consign.test | RUN | 0.602266 | 3.103973 | 2.924426 | 0.001754 | 0.001787 | 0.001684 |
| consign_select.test | RUN | 0.613712 | 3.163685 | 2.932492 | 0.001644 | 0.001867 | 0.001867 |
| coroutine.test | LINK | 0.148696 | 0.335468 | 0.417285 | — | — | — |
| coroutine_select.test | LINK | 0.156966 | 0.327868 | 0.404775 | — | — | — |
| deadline_timer.test | RUN | 0.895986 | 4.094145 | 4.029996 | 0.002914 | 0.003245 | 0.003428 |
| deadline_timer_select.test | RUN | 0.902904 | 4.083828 | 3.963663 | 0.003000 | 0.003062 | 0.003357 |
| deferred.test | RUN | 0.163557 | 0.312537 | 0.433861 | 0.001767 | 0.001817 | 0.001670 |
| deferred_select.test | RUN | 0.167665 | 0.310538 | 0.431773 | 0.001603 | 0.001764 | 0.001686 |
| detached.test | LINK | 0.182134 | 0.348507 | 0.477245 | — | — | — |
| detached_select.test | LINK | 0.179170 | 0.345800 | 0.475318 | — | — | — |
| disposition.test | RUN | 0.175302 | 0.801109 | 0.834594 | 0.001329 | 0.001836 | 0.001681 |
| disposition_select.test | RUN | 0.164280 | 0.788123 | 0.831895 | 0.001109 | 0.001790 | 0.001748 |
| error.test | RUN | 0.151060 | 0.768486 | 0.745407 | 0.001324 | 0.001800 | 0.001725 |
| error_select.test | RUN | 0.150221 | 0.760323 | 0.719825 | 0.001063 | 0.001830 | 0.001630 |
| file_base.test | LINK | 0.189080 | 0.642534 | 0.686838 | — | — | — |
| file_base_select.test | LINK | 0.189626 | 0.638801 | 0.647303 | — | — | — |
| fwd_first.test | LINK | 0.422409 | 0.961284 | 1.391646 | — | — | — |
| fwd_last.test | LINK | 0.422485 | 0.917383 | 1.397547 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.164643 | 0.378033 | 0.498897 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.164812 | 0.379497 | 0.504616 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.639472 | 3.257422 | 2.710075 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.640997 | 3.328507 | 2.718997 | — | — | — |
| generic_raw_protocol.test | LINK | 0.646004 | 3.246577 | 2.733088 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.636878 | 3.322972 | 2.730490 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.557327 | 2.736710 | 2.353797 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.552948 | 2.800940 | 2.352689 | — | — | — |
| generic_stream_protocol.test | LINK | 0.593980 | 2.941097 | 2.524963 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.593829 | 3.044401 | 2.534298 | — | — | — |
| high_resolution_timer.test | LINK | 0.271364 | 0.562361 | 0.786262 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.273652 | 0.584049 | 0.813049 | — | — | — |
| immediate.test | LINK | 0.188720 | 0.423881 | 0.491575 | — | — | — |
| immediate_select.test | LINK | 0.188980 | 0.429114 | 0.490382 | — | — | — |
| inline_executor.test | RUN | 0.227140 | 0.652754 | 0.729988 | 0.001386 | 0.001370 | 0.001280 |
| inline_executor_select.test | RUN | 0.227100 | 0.663247 | 0.722528 | 0.001382 | 0.001431 | 0.001309 |
| inline_or_executor.test | RUN | 0.372837 | 1.927928 | 1.389879 | 0.001368 | 0.001400 | 0.001298 |
| inline_or_executor_select.test | RUN | 0.385146 | 1.969160 | 1.510745 | 0.001275 | 0.001420 | 0.001371 |
| io_context.test | RUN | 0.534128 | 2.916754 | 2.426536 | 0.002390 | 0.002261 | 0.002112 |
| io_context_select.test | RUN | 0.548939 | 2.852155 | 2.398301 | 0.001872 | 0.002106 | 0.002093 |
| io_context_strand.test | RUN | 0.491382 | 2.486769 | 2.112374 | 0.002202 | 0.002218 | 0.002230 |
| io_context_strand_select.test | RUN | 0.499754 | 2.441120 | 2.113819 | 0.001906 | 0.002103 | 0.001989 |
| ip_address.test | LINK | 0.194575 | 0.589668 | 0.612389 | — | — | — |
| ip_address_select.test | LINK | 0.195105 | 0.579547 | 0.611941 | — | — | — |
| ip_address_v4.test | LINK | 0.197726 | 0.620416 | 0.678963 | — | — | — |
| ip_address_v4_select.test | LINK | 0.198490 | 0.616461 | 0.674260 | — | — | — |
| ip_address_v6.test | LINK | 0.245538 | 0.805106 | 0.829924 | — | — | — |
| ip_address_v6_select.test | LINK | 0.242844 | 0.798491 | 0.815692 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.172508 | 0.398094 | 0.539208 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.172759 | 0.394077 | 0.531548 | — | — | — |
| ip_basic_resolver.test | LINK | 0.273235 | 0.567553 | 0.981314 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.275331 | 0.586228 | 1.097246 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.097142 | 0.189492 | 0.394630 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.098038 | 0.190583 | 0.400854 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.170164 | 0.387468 | 0.922778 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.172596 | 0.388734 | 0.925735 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.164193 | 0.368593 | 0.859811 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.166490 | 0.371313 | 0.879581 | — | — | — |
| ip_host_name.test | RUN | 0.176628 | 0.551655 | 0.955279 | 0.001275 | 0.001366 | 0.001566 |
| ip_host_name_select.test | RUN | 0.174001 | 0.501911 | 0.943592 | 0.001120 | 0.001307 | 0.001502 |
| ip_icmp.test | RUN | 0.780975 | 6.570114 | 5.833095 | 0.001378 | 0.001877 | 0.001823 |
| ip_icmp_select.test | RUN | 0.772609 | 6.844120 | 5.714341 | 0.001359 | 0.001864 | 0.001568 |
| ip_multicast.test | RUN | 0.480389 | 3.394248 | 3.338942 | 0.001513 | 0.001986 | 0.001663 |
| ip_multicast_select.test | RUN | 0.480287 | 3.368203 | 3.307401 | 0.001481 | 0.001982 | 0.001831 |
| ip_resolver_query_base.test | LINK | 0.114760 | 0.314076 | 0.395483 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.114083 | 0.318951 | 0.392316 | — | — | — |
| ip_tcp.test | RUN | 1.138601 | 9.733834 | 8.959958 | 0.001959 | 0.002496 | 0.002569 |
| ip_tcp_select.test | RUN | 1.165188 | 10.252070 | 8.657736 | 0.001745 | 0.002704 | 0.002474 |
| ip_udp.test | RUN | 0.823705 | 7.046809 | 6.123458 | 0.001554 | 0.002029 | 0.001811 |
| ip_udp_select.test | RUN | 0.827285 | 7.113815 | 5.941394 | 0.001388 | 0.001934 | 0.001678 |
| ip_unicast.test | RUN | 0.431906 | 3.079503 | 2.861215 | 0.001465 | 0.001926 | 0.001582 |
| ip_unicast_select.test | RUN | 0.440036 | 3.106822 | 2.860018 | 0.001342 | 0.002032 | 0.001827 |
| ip_v6_only.test | RUN | 0.446443 | 3.184553 | 3.031971 | 0.001540 | 0.001969 | 0.001519 |
| ip_v6_only_select.test | RUN | 0.450482 | 3.246689 | 2.988026 | 0.001345 | 0.001782 | 0.001867 |
| is_read_buffered.test | RUN | 0.322880 | 0.996159 | 1.664203 | 0.001342 | 0.001596 | 0.001454 |
| is_read_buffered_select.test | RUN | 0.322328 | 1.041295 | 1.713216 | 0.001231 | 0.001739 | 0.001518 |
| is_write_buffered.test | RUN | 0.313480 | 0.984704 | 1.683883 | 0.001354 | 0.001865 | 0.001627 |
| is_write_buffered_select.test | RUN | 0.330926 | 1.036802 | 1.719254 | 0.001279 | 0.001821 | 0.001436 |
| local_basic_endpoint.test | LINK | 0.165113 | 0.566090 | 0.850883 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.168185 | 0.537751 | 0.847819 | — | — | — |
| local_connect_pair.test | LINK | 0.410743 | 3.142448 | 2.812534 | — | — | — |
| local_connect_pair_select.test | LINK | 0.412463 | 3.115634 | 2.779307 | — | — | — |
| local_datagram_protocol.test | LINK | 0.577315 | 4.084522 | 3.845444 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.580057 | 4.080396 | 3.779373 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.839738 | 3.989987 | 3.816684 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.845998 | 4.038611 | 3.796399 | — | — | — |
| local_stream_protocol.test | LINK | 0.784774 | 3.815658 | 3.672699 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.793371 | 3.827788 | 3.626944 | — | — | — |
| placeholders.test | LINK | 0.147525 | 0.315975 | 0.399678 | — | — | — |
| placeholders_select.test | LINK | 0.154978 | 0.310385 | 0.401814 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.411905 | 0.824249 | 1.252796 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.417605 | 0.869223 | 1.526759 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.425116 | 0.835372 | 1.252993 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.431394 | 0.894650 | 1.500398 | — | — | — |
| posix_descriptor_base.test | LINK | 0.173323 | 0.334687 | 0.401362 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.175927 | 0.333535 | 0.393369 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.773210 | 3.810450 | 3.562499 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.793310 | 3.900924 | 3.707370 | — | — | — |
| prepend.test | RUN | 0.629014 | 3.128884 | 2.873049 | 0.001691 | 0.001863 | 0.001798 |
| prepend_select.test | RUN | 0.631069 | 3.200164 | 2.887148 | 0.001734 | 0.001911 | 0.001443 |
| random_access_file.test | LINK | 0.375138 | 0.748457 | 0.970635 | — | — | — |
| random_access_file_select.test | LINK | 0.384034 | 0.795876 | 1.289350 | — | — | — |
| read.test | RUN | 3.035156 | 19.339728 | 16.411859 | 0.002399 | 0.002113 | 0.002254 |
| read_select.test | RUN | 3.057012 | 19.360639 | 16.553914 | 0.002538 | 0.002349 | 0.002530 |
| read_at.test | RUN | 2.922638 | 27.164717 | 22.362095 | 0.002979 | 0.002868 | 0.002599 |
| read_at_select.test | RUN | 2.919256 | 26.748846 | 22.614616 | 0.002938 | 0.002761 | 0.002799 |
| read_until.test | RUN | 1.319083 | 7.606691 | 5.864285 | 0.001880 | 0.002018 | 0.001809 |
| read_until_select.test | RUN | 1.318099 | 7.644341 | 6.059917 | 0.001824 | 0.001800 | 0.001798 |
| readable_pipe.test | LINK | 0.647536 | 3.163908 | 2.745081 | — | — | — |
| readable_pipe_select.test | LINK | 0.661917 | 3.309732 | 3.080310 | — | — | — |
| recycling_allocator.test | RUN | 0.203920 | 0.481510 | 0.617974 | 0.001602 | 0.001795 | 0.001704 |
| recycling_allocator_select.test | RUN | 0.210121 | 0.487721 | 0.622926 | 0.001484 | 0.001728 | 0.001654 |
| redirect_disposition.test | LINK | 0.831701 | 4.390204 | 4.409774 | — | — | — |
| redirect_disposition_select.test | LINK | 0.844826 | 4.357421 | 4.322047 | — | — | — |
| redirect_error.test | LINK | 0.760083 | 3.684488 | 3.762582 | — | — | — |
| redirect_error_select.test | LINK | 0.770378 | 3.658960 | 3.781999 | — | — | — |
| registered_buffer.test | LINK | 0.200401 | 0.396282 | 0.583228 | — | — | — |
| registered_buffer_select.test | LINK | 0.199258 | 0.392175 | 0.549503 | — | — | — |
| signal_set.test | RUN | 0.610573 | 3.031608 | 2.610104 | 0.001739 | 0.001600 | 0.001711 |
| signal_set_select.test | RUN | 0.638882 | 3.137329 | 2.961444 | 0.001572 | 0.001802 | 0.001725 |
| signal_set_base.test | LINK | 0.176043 | 0.304321 | 0.419714 | — | — | — |
| signal_set_base_select.test | LINK | 0.173563 | 0.315128 | 0.415828 | — | — | — |
| socket_base.test | RUN | 0.803218 | 4.582449 | 4.132554 | 0.001818 | 0.001756 | 0.001958 |
| socket_base_select.test | RUN | 0.813146 | 4.441793 | 4.113084 | 0.001611 | 0.001699 | 0.001938 |
| spawn.test | RUN | 1.317065 | 7.449687 | 6.946391 | 0.001936 | 0.002112 | 0.002095 |
| spawn_select.test | RUN | 1.331395 | 7.462852 | 6.893820 | 0.001970 | 0.002000 | 0.002119 |
| static_thread_pool.test | RUN | 0.358636 | 0.736853 | 0.968541 | 0.001655 | 0.001787 | 0.001737 |
| static_thread_pool_select.test | RUN | 0.372363 | 0.798786 | 1.261805 | 0.001467 | 0.001680 | 0.001684 |
| steady_timer.test | LINK | 0.408333 | 0.830249 | 1.325211 | — | — | — |
| steady_timer_select.test | LINK | 0.407199 | 0.851479 | 1.352198 | — | — | — |
| strand.test | RUN | 0.823325 | 4.178087 | 4.129499 | 0.002546 | 0.002370 | 0.002544 |
| strand_select.test | RUN | 0.861007 | 4.188436 | 3.975279 | 0.002219 | 0.002164 | 0.002531 |
| stream_file.test | LINK | 0.376368 | 0.764876 | 1.029042 | — | — | — |
| stream_file_select.test | LINK | 0.401525 | 0.829828 | 1.259860 | — | — | — |
| streambuf.test | RUN | 0.164724 | 0.628788 | 0.698281 | 0.001391 | 0.001567 | 0.001387 |
| streambuf_select.test | RUN | 0.162483 | 0.621667 | 0.682883 | 0.001451 | 0.001392 | 0.001742 |
| system_timer.test | LINK | 0.527862 | 2.769785 | 2.638040 | — | — | — |
| system_timer_select.test | LINK | 0.529604 | 2.701490 | 2.457671 | — | — | — |
| system_context.test | LINK | 0.242798 | 0.507487 | 0.584608 | — | — | — |
| system_context_select.test | LINK | 0.255953 | 0.556688 | 0.735389 | — | — | — |
| system_executor.test | LINK | 0.316522 | 1.593368 | 1.110518 | — | — | — |
| system_executor_select.test | LINK | 0.327117 | 1.541911 | 1.260611 | — | — | — |
| this_coro.test | LINK | 0.099777 | 0.193640 | 0.228381 | — | — | — |
| this_coro_select.test | LINK | 0.098761 | 0.195078 | 0.232569 | — | — | — |
| thread_pool.test | RUN | 0.372478 | 2.013261 | 1.429498 | 0.002490 | 0.002502 | 0.002458 |
| thread_pool_select.test | RUN | 0.386151 | 2.038481 | 1.557404 | 0.002563 | 0.002511 | 0.002509 |
| time_traits.test | LINK | 0.216067 | 0.473257 | 0.473315 | — | — | — |
| time_traits_select.test | LINK | 0.220246 | 0.580753 | 0.470511 | — | — | — |
| ts_buffer.test | LINK | 0.205975 | 0.630083 | 0.499471 | — | — | — |
| ts_buffer_select.test | LINK | 0.207076 | 0.650113 | 0.502567 | — | — | — |
| ts_executor.test | LINK | 0.284430 | 0.897603 | 0.923239 | — | — | — |
| ts_executor_select.test | LINK | 0.298075 | 0.956852 | 1.586199 | — | — | — |
| ts_internet.test | LINK | 0.312813 | 0.994715 | 1.669194 | — | — | — |
| ts_internet_select.test | LINK | 0.320307 | 1.024202 | 1.604047 | — | — | — |
| ts_io_context.test | LINK | 0.253153 | 0.765442 | 0.969405 | — | — | — |
| ts_io_context_select.test | LINK | 0.265834 | 0.808165 | 1.282184 | — | — | — |
| ts_net.test | LINK | 0.374719 | 1.188132 | 1.989174 | — | — | — |
| ts_net_select.test | LINK | 0.381717 | 1.224183 | 2.037273 | — | — | — |
| ts_netfwd.test | LINK | 0.377041 | 1.212714 | 2.001091 | — | — | — |
| ts_netfwd_select.test | LINK | 0.382432 | 1.176368 | 2.038398 | — | — | — |
| ts_socket.test | LINK | 0.305990 | 0.937777 | 1.526262 | — | — | — |
| ts_socket_select.test | LINK | 0.313591 | 0.955901 | 1.564594 | — | — | — |
| ts_timer.test | LINK | 0.266648 | 0.813026 | 1.363158 | — | — | — |
| ts_timer_select.test | LINK | 0.281255 | 0.865058 | 1.331718 | — | — | — |
| use_awaitable.test | LINK | 0.098148 | 0.285752 | 0.397782 | — | — | — |
| use_awaitable_select.test | LINK | 0.099354 | 0.279624 | 0.391921 | — | — | — |
| wait_traits.test | LINK | 0.098547 | 0.281742 | 0.388776 | — | — | — |
| wait_traits_select.test | LINK | 0.100389 | 0.282563 | 0.392695 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.097204 | 0.280013 | 0.394260 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.100253 | 0.282493 | 0.389545 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.099691 | 0.281094 | 0.387521 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.098248 | 0.284905 | 0.382015 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.098231 | 0.285534 | 0.394193 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.099539 | 0.283669 | 0.392335 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.098660 | 0.283026 | 0.351979 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.100812 | 0.292152 | 0.358179 | — | — | — |
| windows_object_handle.test | LINK | 0.326462 | 0.768789 | 1.016519 | — | — | — |
| windows_object_handle_select.test | LINK | 0.397192 | 0.813713 | 1.293190 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.387042 | 0.811884 | 1.075212 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.406285 | 0.864241 | 1.369617 | — | — | — |
| windows_random_access_handle.test | LINK | 0.379732 | 0.768412 | 0.990099 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.391953 | 0.807600 | 1.259252 | — | — | — |
| windows_stream_handle.test | LINK | 0.374420 | 0.773201 | 0.974254 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.394732 | 0.830662 | 1.265647 | — | — | — |
| writable_pipe.test | LINK | 0.659064 | 3.156824 | 2.999178 | — | — | — |
| writable_pipe_select.test | LINK | 0.669742 | 3.284221 | 3.179986 | — | — | — |
| write.test | RUN | 2.932188 | 16.258924 | 16.222367 | 0.002749 | 0.002474 | 0.002269 |
| write_select.test | RUN | 2.928988 | 16.395457 | 16.531241 | 0.002458 | 0.002522 | 0.002401 |
| write_at.test | RUN | 2.831308 | 22.598834 | 20.732763 | 0.002886 | 0.002438 | 0.002695 |
| write_at_select.test | RUN | 2.856554 | 22.875103 | 21.381097 | 0.002839 | 0.002569 | 0.002234 |
| any_executor.test | RUN | 1.016640 | 7.399547 | 6.252707 | 0.002276 | 0.002439 | 0.002570 |
| blocking.test | RUN | 2.010518 | 9.292383 | 13.267929 | 0.007390 | 0.007462 | 0.006268 |
| blocking_adaptation.test | RUN | 1.024584 | 4.031025 | 6.102131 | 0.004232 | 0.004186 | 0.003958 |
| context_as.test | RUN | 0.534954 | 2.853857 | 2.115474 | 0.001887 | 0.001958 | 0.001830 |
| executor.test | RUN | 0.146101 | 0.297318 | 0.356406 | 0.001779 | 0.001806 | 0.001702 |
| inline_exception_handling.test | RUN | 1.995009 | 8.891311 | 13.452949 | 0.006356 | 0.004991 | 0.005041 |
| invocable_archetype.test | RUN | 0.150083 | 0.294645 | 0.389316 | 0.001800 | 0.001766 | 0.001799 |
| mapping.test | RUN | 2.044567 | 8.765612 | 12.654649 | 0.005027 | 0.005258 | 0.005095 |
| outstanding_work.test | RUN | 0.957037 | 3.746359 | 5.975301 | 0.004197 | 0.004124 | 0.004185 |
| prefer_only.test | RUN | 0.324731 | 1.503369 | 1.363869 | 0.001842 | 0.001721 | 0.001713 |
| relationship.test | RUN | 0.870042 | 3.608181 | 5.726702 | 0.002851 | 0.004063 | 0.003920 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.016× | 1.011×, 1.020× | 1.006× |
| clang | 0.983× | 0.991×, 0.975× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001579s | 0.001611s | 0.001531s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001587s | 0.001615s | 0.001531s | byte equality observed |
| any_completion_handler.test | 8 | 0.001248s | 0.001277s | 0.001221s | byte equality observed |
| any_completion_handler_select.test | 9 | 0.001249s | 0.001248s | 0.001244s | byte equality observed |
| any_io_executor.test | 4 | 0.001560s | 0.001572s | 0.001557s | byte equality observed |
| any_io_executor_select.test | 3 | 0.001565s | 0.001613s | 0.001570s | byte equality observed |
| append.test | 10 | 0.001184s | 0.001194s | 0.001184s | byte equality observed |
| append_select.test | 10 | 0.001164s | 0.001186s | 0.001141s | byte equality observed |
| as_tuple.test | 8 | 0.001264s | 0.001255s | 0.001253s | byte equality observed |
| as_tuple_select.test | 9 | 0.001190s | 0.001194s | 0.001195s | byte equality observed |
| bind_allocator.test | 1 | 0.001605s | 0.001677s | 0.001612s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001397s | 0.001351s | 0.001419s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001118s | 0.001128s | 0.001120s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001020s | 0.001037s | 0.001050s | byte equality observed |
| bind_executor.test | 1 | 0.001651s | 0.001633s | 0.001636s | byte equality observed |
| bind_executor_select.test | 1 | 0.001931s | 0.001984s | 0.001885s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001088s | 0.001079s | 0.001060s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001058s | 0.001079s | 0.001062s | byte equality observed |
| buffer.test | 10 | 0.001030s | 0.001063s | 0.001024s | byte equality observed |
| buffer_select.test | 9 | 0.001022s | 0.001027s | 0.000993s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001353s | 0.001355s | 0.001359s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001274s | 0.001309s | 0.001270s | byte equality observed |
| buffered_stream.test | 10 | 0.001299s | 0.001322s | 0.001285s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001275s | 0.001295s | 0.001294s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001329s | 0.001323s | 0.001303s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001283s | 0.001310s | 0.001284s | byte equality observed |
| buffers_iterator.test | 10 | 0.001013s | 0.000994s | 0.000981s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000982s | 0.000991s | 0.000969s | byte equality observed |
| cancel_after.test | 1 | 0.003324s | 0.003623s | 0.003179s | byte equality observed |
| cancel_after_select.test | 1 | 0.002714s | 0.002883s | 0.002738s | byte equality observed |
| cancel_at.test | 1 | 0.003535s | 0.003668s | 0.003503s | byte equality observed |
| cancel_at_select.test | 1 | 0.003563s | 0.003619s | 0.003345s | byte equality observed |
| co_composed.test | 10 | 0.001014s | 0.001029s | 0.001054s | byte equality observed |
| co_composed_select.test | 10 | 0.000991s | 0.000996s | 0.001026s | byte equality observed |
| compose.test | 1 | 0.001715s | 0.001747s | 0.001747s | byte equality observed |
| compose_select.test | 1 | 0.001403s | 0.001419s | 0.001397s | byte equality observed |
| composed.test | 1 | 0.002022s | 0.002018s | 0.001997s | byte equality observed |
| composed_select.test | 1 | 0.001568s | 0.001556s | 0.001482s | byte equality observed |
| config.test | 9 | 0.001134s | 0.001075s | 0.001072s | byte equality observed |
| config_select.test | 10 | 0.001076s | 0.001071s | 0.001107s | byte equality observed |
| connect_pipe.test | 10 | 0.001101s | 0.001114s | 0.001080s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001089s | 0.001104s | 0.001066s | byte equality observed |
| consign.test | 10 | 0.001072s | 0.001068s | 0.001047s | byte equality observed |
| consign_select.test | 10 | 0.001012s | 0.001014s | 0.001027s | byte equality observed |
| deadline_timer.test | 1 | 0.002342s | 0.002325s | 0.002312s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002092s | 0.002145s | 0.002119s | byte equality observed |
| deferred.test | 10 | 0.000973s | 0.001001s | 0.000987s | byte equality observed |
| deferred_select.test | 10 | 0.000937s | 0.000955s | 0.000932s | byte equality observed |
| disposition.test | 10 | 0.000991s | 0.000998s | 0.000972s | byte equality observed |
| disposition_select.test | 10 | 0.000982s | 0.001005s | 0.000963s | byte equality observed |
| error.test | 10 | 0.000963s | 0.000981s | 0.000952s | byte equality observed |
| error_select.test | 10 | 0.000952s | 0.000985s | 0.000967s | byte equality observed |
| inline_executor.test | 10 | 0.000963s | 0.000985s | 0.000970s | byte equality observed |
| inline_executor_select.test | 10 | 0.000973s | 0.000984s | 0.000969s | byte equality observed |
| inline_or_executor.test | 10 | 0.000967s | 0.001003s | 0.000965s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000962s | 0.001001s | 0.000962s | byte equality observed |
| io_context.test | 1 | 0.001833s | 0.001884s | 0.001900s | byte equality observed |
| io_context_select.test | 1 | 0.002223s | 0.002217s | 0.002236s | byte equality observed |
| io_context_strand.test | 1 | 0.002250s | 0.002245s | 0.002203s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001981s | 0.001988s | 0.001976s | byte equality observed |
| ip_host_name.test | 10 | 0.001005s | 0.001021s | 0.000987s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000950s | 0.000951s | 0.000947s | byte equality observed |
| ip_icmp.test | 10 | 0.000971s | 0.000991s | 0.000961s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000975s | 0.000987s | 0.000959s | byte equality observed |
| ip_multicast.test | 10 | 0.001055s | 0.001087s | 0.001051s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001039s | 0.001043s | 0.001022s | byte equality observed |
| ip_tcp.test | 10 | 0.001440s | 0.001467s | 0.001457s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001381s | 0.001385s | 0.001367s | byte equality observed |
| ip_udp.test | 10 | 0.001069s | 0.001108s | 0.001066s | byte equality observed |
| ip_udp_select.test | 10 | 0.001060s | 0.001114s | 0.001046s | byte equality observed |
| ip_unicast.test | 10 | 0.001031s | 0.001077s | 0.001026s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001012s | 0.001043s | 0.001025s | byte equality observed |
| ip_v6_only.test | 10 | 0.001036s | 0.001087s | 0.001052s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001037s | 0.001080s | 0.001007s | byte equality observed |
| is_read_buffered.test | 10 | 0.000994s | 0.001017s | 0.000937s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000988s | 0.000975s | 0.000941s | byte equality observed |
| is_write_buffered.test | 10 | 0.000994s | 0.001002s | 0.000931s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001004s | 0.000983s | 0.000930s | byte equality observed |
| prepend.test | 10 | 0.001074s | 0.001078s | 0.001022s | byte equality observed |
| prepend_select.test | 10 | 0.001038s | 0.001011s | 0.001022s | byte equality observed |
| read.test | 10 | 0.001456s | 0.001444s | 0.001399s | byte equality observed |
| read_at.test | 10 | 0.001795s | 0.001832s | 0.001676s | byte equality observed |
| read_at_select.test | 10 | 0.001759s | 0.001785s | 0.001652s | byte equality observed |
| read_select.test | 10 | 0.001461s | 0.001395s | 0.001436s | byte equality observed |
| read_until.test | 10 | 0.001173s | 0.001144s | 0.001173s | byte equality observed |
| read_until_select.test | 10 | 0.001185s | 0.001159s | 0.001160s | byte equality observed |
| recycling_allocator.test | 10 | 0.000988s | 0.001007s | 0.001003s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000979s | 0.000965s | 0.001051s | byte equality observed |
| signal_set.test | 10 | 0.001023s | 0.001001s | 0.001033s | byte equality observed |
| signal_set_select.test | 10 | 0.001026s | 0.001019s | 0.000995s | byte equality observed |
| socket_base.test | 10 | 0.001148s | 0.001116s | 0.001136s | byte equality observed |
| socket_base_select.test | 10 | 0.001111s | 0.001117s | 0.001132s | byte equality observed |
| spawn.test | 10 | 0.001237s | 0.001200s | 0.001200s | byte equality observed |
| spawn_select.test | 10 | 0.001200s | 0.001228s | 0.001211s | byte equality observed |
| static_thread_pool.test | 10 | 0.001023s | 0.000978s | 0.000973s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000984s | 0.000984s | 0.000976s | byte equality observed |
| strand.test | 1 | 0.001957s | 0.001885s | 0.001852s | byte equality observed |
| strand_select.test | 1 | 0.001616s | 0.001599s | 0.001616s | byte equality observed |
| streambuf.test | 10 | 0.001056s | 0.001062s | 0.001048s | byte equality observed |
| streambuf_select.test | 10 | 0.001015s | 0.001029s | 0.001028s | byte equality observed |
| thread_pool.test | 10 | 0.002211s | 0.002143s | 0.002177s | byte equality observed |
| thread_pool_select.test | 10 | 0.002208s | 0.002166s | 0.002156s | byte equality observed |
| write.test | 10 | 0.001508s | 0.001482s | 0.001475s | byte equality observed |
| write_at.test | 10 | 0.001622s | 0.001637s | 0.001575s | byte equality observed |
| write_at_select.test | 10 | 0.001614s | 0.001634s | 0.001578s | byte equality observed |
| write_select.test | 10 | 0.001492s | 0.001464s | 0.001424s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
