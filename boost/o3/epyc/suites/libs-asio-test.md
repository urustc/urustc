# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.717220 | 3.745578 | 3.404314 | 0.002392 | 0.002528 | 0.002485 |
| any_completion_executor_select.test | RUN | 0.754027 | 3.719476 | 3.739895 | 0.002405 | 0.002277 | 0.002254 |
| any_completion_handler.test | RUN | 0.758732 | 3.423606 | 3.155091 | 0.001990 | 0.001878 | 0.001715 |
| any_completion_handler_select.test | RUN | 0.751690 | 3.533080 | 3.396217 | 0.001975 | 0.002012 | 0.001860 |
| any_io_executor.test | RUN | 0.799835 | 4.014573 | 3.838725 | 0.002306 | 0.002499 | 0.002366 |
| any_io_executor_select.test | RUN | 0.799341 | 3.992031 | 4.010145 | 0.002114 | 0.002288 | 0.002185 |
| append.test | RUN | 0.594831 | 3.191279 | 2.788307 | 0.001588 | 0.001926 | 0.001804 |
| append_select.test | RUN | 0.643608 | 3.298814 | 2.877795 | 0.001676 | 0.001890 | 0.001797 |
| as_tuple.test | RUN | 0.774023 | 3.907026 | 4.023135 | 0.002036 | 0.001829 | 0.001891 |
| as_tuple_select.test | RUN | 0.816104 | 3.889053 | 3.999526 | 0.001634 | 0.001986 | 0.001866 |
| associated_allocator.test | LINK | 0.172724 | 0.335214 | 0.458189 | — | — | — |
| associated_allocator_select.test | LINK | 0.179412 | 0.340336 | 0.461731 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.188872 | 0.367042 | 0.493098 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.187188 | 0.371436 | 0.489703 | — | — | — |
| associated_executor.test | LINK | 0.269766 | 0.623746 | 0.787390 | — | — | — |
| associated_executor_select.test | LINK | 0.270387 | 0.639673 | 0.788975 | — | — | — |
| associated_immediate_executor.test | LINK | 0.255374 | 0.580346 | 0.724556 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.250008 | 0.596565 | 0.730111 | — | — | — |
| associator.test | LINK | 0.146841 | 0.292278 | 0.395382 | — | — | — |
| associator_select.test | LINK | 0.143371 | 0.279285 | 0.356540 | — | — | — |
| awaitable.test | LINK | 0.141262 | 0.286236 | 0.390288 | — | — | — |
| awaitable_select.test | LINK | 0.143571 | 0.277583 | 0.390336 | — | — | — |
| basic_datagram_socket.test | LINK | 0.433135 | 0.885254 | 1.473601 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.437119 | 0.918075 | 1.510020 | — | — | — |
| basic_deadline_timer.test | LINK | 0.500057 | 1.062072 | 1.685107 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.506850 | 1.077504 | 1.714878 | — | — | — |
| basic_file.test | LINK | 0.142204 | 0.296843 | 0.380457 | — | — | — |
| basic_file_select.test | LINK | 0.142771 | 0.289588 | 0.382437 | — | — | — |
| basic_random_access_file.test | LINK | 0.143093 | 0.285737 | 0.380468 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.141369 | 0.284856 | 0.378643 | — | — | — |
| basic_raw_socket.test | LINK | 0.427843 | 0.893457 | 1.480868 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.429190 | 0.931422 | 1.504394 | — | — | — |
| basic_readable_pipe.test | LINK | 0.415095 | 0.842142 | 1.255062 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.428504 | 0.913876 | 1.518018 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.426731 | 0.897520 | 1.462587 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.442454 | 0.907917 | 1.484982 | — | — | — |
| basic_signal_set.test | LINK | 0.396408 | 0.837884 | 1.091887 | — | — | — |
| basic_signal_set_select.test | LINK | 0.421843 | 0.883240 | 1.377968 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.423167 | 0.878223 | 1.399727 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.441369 | 0.929820 | 1.463900 | — | — | — |
| basic_stream_file.test | LINK | 0.145250 | 0.289947 | 0.395859 | — | — | — |
| basic_stream_file_select.test | LINK | 0.144073 | 0.298975 | 0.384732 | — | — | — |
| basic_stream_socket.test | LINK | 0.424533 | 0.904630 | 1.441750 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.434114 | 0.899074 | 1.429090 | — | — | — |
| basic_streambuf.test | LINK | 0.219813 | 0.416775 | 0.573900 | — | — | — |
| basic_streambuf_select.test | LINK | 0.228010 | 0.419484 | 0.577339 | — | — | — |
| basic_waitable_timer.test | LINK | 0.400149 | 0.834958 | 1.337260 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.414750 | 0.847835 | 1.351876 | — | — | — |
| basic_writable_pipe.test | LINK | 0.419460 | 0.859877 | 1.242186 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.425326 | 0.919853 | 1.511075 | — | — | — |
| bind_allocator.test | RUN | 0.677773 | 3.262257 | 3.151169 | 0.002176 | 0.002167 | 0.002195 |
| bind_allocator_select.test | RUN | 0.690310 | 3.269233 | 3.132182 | 0.001761 | 0.001838 | 0.001601 |
| bind_cancellation_slot.test | RUN | 0.679144 | 3.249936 | 3.163836 | 0.001391 | 0.001554 | 0.001332 |
| bind_cancellation_slot_select.test | RUN | 0.693137 | 3.280187 | 3.037931 | 0.001266 | 0.001482 | 0.001392 |
| bind_executor.test | RUN | 0.452617 | 2.264125 | 1.938449 | 0.002070 | 0.002064 | 0.002054 |
| bind_executor_select.test | RUN | 0.463337 | 2.291335 | 1.900475 | 0.001758 | 0.001814 | 0.001832 |
| bind_immediate_executor.test | RUN | 0.347171 | 1.853225 | 1.248360 | 0.001475 | 0.001341 | 0.001298 |
| bind_immediate_executor_select.test | RUN | 0.361438 | 1.817101 | 1.382577 | 0.001420 | 0.001400 | 0.001267 |
| buffer.test | RUN | 0.230865 | 0.779070 | 0.755606 | 0.001421 | 0.001310 | 0.001250 |
| buffer_select.test | RUN | 0.233339 | 0.774277 | 0.756361 | 0.001422 | 0.001324 | 0.001390 |
| buffer_registration.test | LINK | 0.175946 | 0.397655 | 0.455414 | — | — | — |
| buffer_registration_select.test | LINK | 0.174490 | 0.397650 | 0.454979 | — | — | — |
| buffered_read_stream.test | RUN | 0.761794 | 4.895737 | 4.394437 | 0.001771 | 0.002045 | 0.002336 |
| buffered_read_stream_select.test | RUN | 0.769832 | 5.093385 | 4.665131 | 0.001676 | 0.002049 | 0.002306 |
| buffered_stream.test | RUN | 1.228933 | 7.668838 | 7.708934 | 0.002422 | 0.002312 | 0.002210 |
| buffered_stream_select.test | RUN | 1.289857 | 7.724231 | 7.456209 | 0.002278 | 0.002321 | 0.002056 |
| buffered_write_stream.test | RUN | 1.271984 | 6.599607 | 6.546917 | 0.002210 | 0.002344 | 0.002340 |
| buffered_write_stream_select.test | RUN | 1.322122 | 6.720108 | 6.319921 | 0.002048 | 0.002397 | 0.002280 |
| buffers_iterator.test | RUN | 0.352142 | 0.637088 | 1.087529 | 0.001578 | 0.001761 | 0.001666 |
| buffers_iterator_select.test | RUN | 0.350174 | 0.622373 | 1.084437 | 0.001768 | 0.001730 | 0.001709 |
| cancel_after.test | RUN | 1.053979 | 5.193148 | 4.854423 | 0.004128 | 0.003982 | 0.003834 |
| cancel_after_select.test | RUN | 1.048512 | 5.240700 | 4.794994 | 0.003202 | 0.003818 | 0.003637 |
| cancel_at.test | RUN | 1.064249 | 4.629721 | 4.628201 | 0.003601 | 0.003483 | 0.003378 |
| cancel_at_select.test | RUN | 1.048797 | 4.622269 | 4.552087 | 0.003133 | 0.003358 | 0.003190 |
| cancellation_signal.test | LINK | 0.168568 | 0.240075 | 0.289789 | — | — | — |
| cancellation_signal_select.test | LINK | 0.185118 | 0.241249 | 0.294389 | — | — | — |
| cancellation_state.test | LINK | 0.191069 | 0.238416 | 0.365033 | — | — | — |
| cancellation_state_select.test | LINK | 0.195394 | 0.240332 | 0.434160 | — | — | — |
| cancellation_type.test | LINK | 0.145044 | 0.188700 | 0.379489 | — | — | — |
| cancellation_type_select.test | LINK | 0.147132 | 0.194360 | 0.379284 | — | — | — |
| co_composed.test | RUN | 0.146776 | 0.227368 | 0.362362 | 0.001694 | 0.001546 | 0.001658 |
| co_composed_select.test | RUN | 0.147490 | 0.246680 | 0.354469 | 0.001698 | 0.001381 | 0.001623 |
| co_spawn.test | LINK | 0.144972 | 0.237945 | 0.381166 | — | — | — |
| co_spawn_select.test | LINK | 0.144161 | 0.275641 | 0.384402 | — | — | — |
| completion_condition.test | LINK | 0.183094 | 0.419393 | 0.480686 | — | — | — |
| completion_condition_select.test | LINK | 0.183984 | 0.405410 | 0.484539 | — | — | — |
| compose.test | RUN | 0.852888 | 4.040037 | 4.029921 | 0.002340 | 0.002230 | 0.002208 |
| compose_select.test | RUN | 0.866216 | 3.946867 | 3.998539 | 0.001902 | 0.002200 | 0.002263 |
| composed.test | RUN | 0.860745 | 3.938939 | 3.907962 | 0.002078 | 0.001924 | 0.001898 |
| composed_select.test | RUN | 0.850874 | 3.932430 | 3.821058 | 0.001858 | 0.001770 | 0.001796 |
| config.test | RUN | 0.441294 | 2.497578 | 1.702207 | 0.001934 | 0.001892 | 0.001727 |
| config_select.test | RUN | 0.461182 | 2.676809 | 2.060957 | 0.002127 | 0.001897 | 0.001730 |
| connect.test | LINK | 1.455963 | 8.217106 | 8.235936 | — | — | — |
| connect_select.test | LINK | 1.480973 | 8.217956 | 8.188992 | — | — | — |
| connect_pipe.test | RUN | 0.727407 | 3.183909 | 3.082118 | 0.002004 | 0.001581 | 0.001789 |
| connect_pipe_select.test | RUN | 0.746192 | 3.342330 | 3.274733 | 0.001762 | 0.001974 | 0.001743 |
| consign.test | RUN | 0.617563 | 3.158203 | 2.743879 | 0.001752 | 0.001802 | 0.001759 |
| consign_select.test | RUN | 0.637278 | 3.258715 | 2.729064 | 0.001879 | 0.001902 | 0.001474 |
| coroutine.test | LINK | 0.157878 | 0.323671 | 0.425845 | — | — | — |
| coroutine_select.test | LINK | 0.158110 | 0.327531 | 0.405835 | — | — | — |
| deadline_timer.test | RUN | 0.939400 | 4.074119 | 4.037827 | 0.003298 | 0.003246 | 0.002982 |
| deadline_timer_select.test | RUN | 0.925810 | 4.023589 | 4.013360 | 0.003288 | 0.002528 | 0.002956 |
| deferred.test | RUN | 0.162603 | 0.312481 | 0.385143 | 0.001587 | 0.001818 | 0.001657 |
| deferred_select.test | RUN | 0.160671 | 0.311781 | 0.387034 | 0.001694 | 0.001739 | 0.001730 |
| detached.test | LINK | 0.177230 | 0.341624 | 0.431209 | — | — | — |
| detached_select.test | LINK | 0.180573 | 0.352026 | 0.439254 | — | — | — |
| disposition.test | RUN | 0.190014 | 0.798092 | 0.804035 | 0.001481 | 0.001794 | 0.001788 |
| disposition_select.test | RUN | 0.169564 | 0.787993 | 0.801017 | 0.001432 | 0.001768 | 0.001768 |
| error.test | RUN | 0.154842 | 0.757389 | 0.708483 | 0.001364 | 0.001728 | 0.001762 |
| error_select.test | RUN | 0.157057 | 0.752138 | 0.714799 | 0.001399 | 0.001774 | 0.001724 |
| file_base.test | LINK | 0.189444 | 0.632452 | 0.798439 | — | — | — |
| file_base_select.test | LINK | 0.191813 | 0.563175 | 0.710944 | — | — | — |
| fwd_first.test | LINK | 0.431688 | 0.922785 | 1.415051 | — | — | — |
| fwd_last.test | LINK | 0.426946 | 0.902588 | 1.392515 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.166058 | 0.373179 | 0.497054 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.166522 | 0.376771 | 0.497839 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.649960 | 3.198050 | 2.707535 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.646106 | 3.315158 | 2.691683 | — | — | — |
| generic_raw_protocol.test | LINK | 0.652709 | 3.196569 | 2.775712 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.650775 | 3.317243 | 2.778353 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.562790 | 2.733988 | 2.318128 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.565714 | 2.777006 | 2.312968 | — | — | — |
| generic_stream_protocol.test | LINK | 0.600002 | 2.943944 | 2.482386 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.601791 | 3.013408 | 2.488098 | — | — | — |
| high_resolution_timer.test | LINK | 0.271020 | 0.552523 | 0.779879 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.280541 | 0.572338 | 0.803378 | — | — | — |
| immediate.test | LINK | 0.195494 | 0.424918 | 0.485884 | — | — | — |
| immediate_select.test | LINK | 0.193262 | 0.429363 | 0.486228 | — | — | — |
| inline_executor.test | RUN | 0.232666 | 0.653503 | 0.727241 | 0.001441 | 0.001345 | 0.001300 |
| inline_executor_select.test | RUN | 0.232747 | 0.657772 | 0.731483 | 0.001355 | 0.001334 | 0.001372 |
| inline_or_executor.test | RUN | 0.379420 | 1.899624 | 1.400775 | 0.001491 | 0.001365 | 0.001311 |
| inline_or_executor_select.test | RUN | 0.386412 | 1.973294 | 1.524217 | 0.001482 | 0.001371 | 0.001344 |
| io_context.test | RUN | 0.546996 | 2.891991 | 2.420545 | 0.002288 | 0.002187 | 0.002112 |
| io_context_select.test | RUN | 0.552154 | 2.851309 | 2.412035 | 0.002044 | 0.002369 | 0.002162 |
| io_context_strand.test | RUN | 0.504912 | 2.475008 | 2.105388 | 0.002336 | 0.002248 | 0.002242 |
| io_context_strand_select.test | RUN | 0.511354 | 2.425416 | 2.096234 | 0.002010 | 0.002085 | 0.002027 |
| ip_address.test | LINK | 0.198729 | 0.576711 | 0.609737 | — | — | — |
| ip_address_select.test | LINK | 0.198965 | 0.582505 | 0.605880 | — | — | — |
| ip_address_v4.test | LINK | 0.203195 | 0.615976 | 0.663539 | — | — | — |
| ip_address_v4_select.test | LINK | 0.202335 | 0.608600 | 0.661693 | — | — | — |
| ip_address_v6.test | LINK | 0.251432 | 0.796337 | 0.814843 | — | — | — |
| ip_address_v6_select.test | LINK | 0.247697 | 0.792050 | 0.816026 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.177356 | 0.395068 | 0.524555 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.175385 | 0.391451 | 0.527978 | — | — | — |
| ip_basic_resolver.test | LINK | 0.289934 | 0.562352 | 1.143679 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.282801 | 0.578074 | 1.079015 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.097957 | 0.189338 | 0.393278 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.100016 | 0.189321 | 0.394235 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.173771 | 0.383556 | 0.896613 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.174974 | 0.385456 | 0.896282 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.166987 | 0.370918 | 0.844312 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.169717 | 0.370838 | 0.876093 | — | — | — |
| ip_host_name.test | RUN | 0.179347 | 0.500195 | 0.940614 | 0.001433 | 0.001349 | 0.001740 |
| ip_host_name_select.test | RUN | 0.178534 | 0.538996 | 0.967497 | 0.001271 | 0.001616 | 0.001709 |
| ip_icmp.test | RUN | 0.788369 | 6.567643 | 5.821198 | 0.001463 | 0.001921 | 0.001648 |
| ip_icmp_select.test | RUN | 0.799211 | 6.788151 | 5.667246 | 0.001396 | 0.001868 | 0.001702 |
| ip_multicast.test | RUN | 0.476735 | 3.367235 | 3.333491 | 0.001625 | 0.001862 | 0.001819 |
| ip_multicast_select.test | RUN | 0.487772 | 3.348534 | 3.316263 | 0.001536 | 0.001840 | 0.001821 |
| ip_resolver_query_base.test | LINK | 0.116593 | 0.313878 | 0.391719 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.116478 | 0.318778 | 0.399367 | — | — | — |
| ip_tcp.test | RUN | 1.178573 | 9.836184 | 8.811954 | 0.002080 | 0.002512 | 0.002264 |
| ip_tcp_select.test | RUN | 1.168587 | 10.229956 | 8.556639 | 0.001847 | 0.002706 | 0.002096 |
| ip_udp.test | RUN | 0.851584 | 7.035574 | 6.154783 | 0.001557 | 0.001982 | 0.001904 |
| ip_udp_select.test | RUN | 0.840663 | 7.156628 | 5.979375 | 0.001467 | 0.001910 | 0.001710 |
| ip_unicast.test | RUN | 0.435420 | 3.078473 | 2.942722 | 0.001517 | 0.001981 | 0.001666 |
| ip_unicast_select.test | RUN | 0.439950 | 3.117784 | 2.940031 | 0.001352 | 0.001804 | 0.001836 |
| ip_v6_only.test | RUN | 0.449087 | 3.197948 | 3.043941 | 0.001553 | 0.002000 | 0.001592 |
| ip_v6_only_select.test | RUN | 0.458210 | 3.269582 | 3.011520 | 0.001390 | 0.001498 | 0.001604 |
| is_read_buffered.test | RUN | 0.321290 | 1.000404 | 1.653397 | 0.001419 | 0.001833 | 0.001268 |
| is_read_buffered_select.test | RUN | 0.324870 | 1.026933 | 1.696356 | 0.001304 | 0.001768 | 0.001652 |
| is_write_buffered.test | RUN | 0.319493 | 0.987711 | 1.626498 | 0.001411 | 0.001785 | 0.001730 |
| is_write_buffered_select.test | RUN | 0.323563 | 1.013525 | 1.651972 | 0.001341 | 0.001775 | 0.001536 |
| local_basic_endpoint.test | LINK | 0.168660 | 0.552184 | 0.893899 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.167254 | 0.555684 | 0.886581 | — | — | — |
| local_connect_pair.test | LINK | 0.414068 | 3.133246 | 2.814893 | — | — | — |
| local_connect_pair_select.test | LINK | 0.417210 | 3.109326 | 2.781067 | — | — | — |
| local_datagram_protocol.test | LINK | 0.692596 | 4.075286 | 3.905747 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.739996 | 4.068691 | 3.808056 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.861154 | 3.924239 | 3.825186 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.870841 | 3.996182 | 3.819521 | — | — | — |
| local_stream_protocol.test | LINK | 0.788172 | 3.690034 | 3.639488 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.778635 | 3.849020 | 3.581040 | — | — | — |
| placeholders.test | LINK | 0.164832 | 0.312464 | 0.429298 | — | — | — |
| placeholders_select.test | LINK | 0.162229 | 0.298869 | 0.431272 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.427842 | 0.835787 | 1.191511 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.418196 | 0.893595 | 1.473413 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.437538 | 0.839960 | 1.185560 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.455640 | 0.876471 | 1.479282 | — | — | — |
| posix_descriptor_base.test | LINK | 0.178626 | 0.330639 | 0.424849 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.177934 | 0.329705 | 0.427860 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.817703 | 3.832979 | 3.556832 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.834607 | 3.905758 | 3.676493 | — | — | — |
| prepend.test | RUN | 0.635516 | 3.144603 | 2.865932 | 0.001704 | 0.001880 | 0.001609 |
| prepend_select.test | RUN | 0.643789 | 3.217338 | 2.891702 | 0.001666 | 0.001850 | 0.001749 |
| random_access_file.test | LINK | 0.388604 | 0.756062 | 0.974984 | — | — | — |
| random_access_file_select.test | LINK | 0.399140 | 0.811718 | 1.252678 | — | — | — |
| read.test | RUN | 3.064853 | 19.907641 | 16.437556 | 0.002551 | 0.002524 | 0.002441 |
| read_select.test | RUN | 3.073064 | 19.812237 | 16.565983 | 0.002514 | 0.002295 | 0.002251 |
| read_at.test | RUN | 2.948283 | 27.519897 | 22.248416 | 0.003289 | 0.002778 | 0.002388 |
| read_at_select.test | RUN | 2.990331 | 27.269389 | 22.609944 | 0.002953 | 0.002940 | 0.002721 |
| read_until.test | RUN | 1.327647 | 7.672755 | 5.911533 | 0.001852 | 0.001949 | 0.001815 |
| read_until_select.test | RUN | 1.345763 | 7.717275 | 6.065870 | 0.001865 | 0.001966 | 0.002014 |
| readable_pipe.test | LINK | 0.656523 | 3.187383 | 2.712672 | — | — | — |
| readable_pipe_select.test | LINK | 0.668975 | 3.355095 | 3.058132 | — | — | — |
| recycling_allocator.test | RUN | 0.203994 | 0.472729 | 0.618659 | 0.001521 | 0.001587 | 0.001729 |
| recycling_allocator_select.test | RUN | 0.205617 | 0.482416 | 0.617749 | 0.001723 | 0.001628 | 0.001641 |
| redirect_disposition.test | LINK | 0.858121 | 4.457955 | 4.349601 | — | — | — |
| redirect_disposition_select.test | LINK | 0.867241 | 4.454301 | 4.268882 | — | — | — |
| redirect_error.test | LINK | 0.779836 | 3.746428 | 3.801886 | — | — | — |
| redirect_error_select.test | LINK | 0.795244 | 3.735676 | 3.795844 | — | — | — |
| registered_buffer.test | LINK | 0.204442 | 0.421569 | 0.542372 | — | — | — |
| registered_buffer_select.test | LINK | 0.200695 | 0.408307 | 0.554267 | — | — | — |
| signal_set.test | RUN | 0.633390 | 3.135907 | 2.619272 | 0.001781 | 0.001904 | 0.001736 |
| signal_set_select.test | RUN | 0.644084 | 3.257402 | 2.858655 | 0.001791 | 0.001932 | 0.001698 |
| signal_set_base.test | LINK | 0.178998 | 0.336650 | 0.406000 | — | — | — |
| signal_set_base_select.test | LINK | 0.177914 | 0.335464 | 0.409834 | — | — | — |
| socket_base.test | RUN | 0.835654 | 4.786495 | 4.066079 | 0.001716 | 0.001982 | 0.001983 |
| socket_base_select.test | RUN | 0.833219 | 4.591553 | 4.042729 | 0.001993 | 0.001842 | 0.001871 |
| spawn.test | RUN | 1.309973 | 7.672160 | 6.730394 | 0.001705 | 0.002205 | 0.002044 |
| spawn_select.test | RUN | 1.326974 | 7.671721 | 6.750453 | 0.002088 | 0.002090 | 0.001936 |
| static_thread_pool.test | RUN | 0.377838 | 0.734268 | 0.966028 | 0.001587 | 0.001980 | 0.001662 |
| static_thread_pool_select.test | RUN | 0.382569 | 0.808400 | 1.237460 | 0.001420 | 0.001766 | 0.001668 |
| steady_timer.test | LINK | 0.400060 | 0.859122 | 1.336327 | — | — | — |
| steady_timer_select.test | LINK | 0.429004 | 0.871463 | 1.365221 | — | — | — |
| strand.test | RUN | 0.861884 | 4.263378 | 4.193589 | 0.002462 | 0.002177 | 0.002544 |
| strand_select.test | RUN | 0.884217 | 4.212544 | 4.077017 | 0.002397 | 0.002422 | 0.002557 |
| stream_file.test | LINK | 0.383953 | 0.776781 | 0.969141 | — | — | — |
| stream_file_select.test | LINK | 0.401861 | 0.826015 | 1.256804 | — | — | — |
| streambuf.test | RUN | 0.174028 | 0.628997 | 0.694794 | 0.001302 | 0.001695 | 0.001372 |
| streambuf_select.test | RUN | 0.161932 | 0.617926 | 0.679132 | 0.001247 | 0.001380 | 0.001732 |
| system_timer.test | LINK | 0.531704 | 2.759348 | 2.724864 | — | — | — |
| system_timer_select.test | LINK | 0.538281 | 2.694302 | 2.552747 | — | — | — |
| system_context.test | LINK | 0.247724 | 0.503860 | 0.577577 | — | — | — |
| system_context_select.test | LINK | 0.258242 | 0.538621 | 0.725082 | — | — | — |
| system_executor.test | LINK | 0.321184 | 1.571689 | 1.098673 | — | — | — |
| system_executor_select.test | LINK | 0.330067 | 1.549559 | 1.234346 | — | — | — |
| this_coro.test | LINK | 0.101110 | 0.190004 | 0.230512 | — | — | — |
| this_coro_select.test | LINK | 0.101180 | 0.198105 | 0.231110 | — | — | — |
| thread_pool.test | RUN | 0.379276 | 2.011897 | 1.411997 | 0.002663 | 0.002574 | 0.002493 |
| thread_pool_select.test | RUN | 0.388570 | 2.016815 | 1.548110 | 0.002409 | 0.002518 | 0.002492 |
| time_traits.test | LINK | 0.216177 | 0.421445 | 0.464440 | — | — | — |
| time_traits_select.test | LINK | 0.214782 | 0.537804 | 0.468283 | — | — | — |
| ts_buffer.test | LINK | 0.207640 | 0.644224 | 0.494620 | — | — | — |
| ts_buffer_select.test | LINK | 0.208554 | 0.646677 | 0.494417 | — | — | — |
| ts_executor.test | LINK | 0.287907 | 0.918657 | 0.902277 | — | — | — |
| ts_executor_select.test | LINK | 0.297873 | 0.950056 | 1.160623 | — | — | — |
| ts_internet.test | LINK | 0.316296 | 0.974754 | 1.604505 | — | — | — |
| ts_internet_select.test | LINK | 0.319762 | 1.029877 | 1.602052 | — | — | — |
| ts_io_context.test | LINK | 0.255073 | 0.750691 | 0.999272 | — | — | — |
| ts_io_context_select.test | LINK | 0.264906 | 0.804651 | 1.266161 | — | — | — |
| ts_net.test | LINK | 0.375635 | 1.181031 | 2.018769 | — | — | — |
| ts_net_select.test | LINK | 0.383376 | 1.223464 | 1.987155 | — | — | — |
| ts_netfwd.test | LINK | 0.375680 | 1.210088 | 1.994202 | — | — | — |
| ts_netfwd_select.test | LINK | 0.379330 | 1.231659 | 2.019764 | — | — | — |
| ts_socket.test | LINK | 0.312592 | 0.957042 | 1.518085 | — | — | — |
| ts_socket_select.test | LINK | 0.315609 | 0.938087 | 1.547297 | — | — | — |
| ts_timer.test | LINK | 0.271620 | 0.837039 | 1.339209 | — | — | — |
| ts_timer_select.test | LINK | 0.280274 | 0.861939 | 1.346278 | — | — | — |
| use_awaitable.test | LINK | 0.101388 | 0.279089 | 0.391214 | — | — | — |
| use_awaitable_select.test | LINK | 0.100090 | 0.291394 | 0.347892 | — | — | — |
| wait_traits.test | LINK | 0.098809 | 0.282481 | 0.354684 | — | — | — |
| wait_traits_select.test | LINK | 0.099837 | 0.283108 | 0.384647 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.101463 | 0.282384 | 0.382346 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.099889 | 0.280637 | 0.353090 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.102481 | 0.290399 | 0.367915 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.098741 | 0.285916 | 0.383407 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.098600 | 0.286388 | 0.348592 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.098857 | 0.282378 | 0.384765 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.099823 | 0.293038 | 0.360038 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.100141 | 0.276371 | 0.351619 | — | — | — |
| windows_object_handle.test | LINK | 0.380295 | 0.760384 | 1.005534 | — | — | — |
| windows_object_handle_select.test | LINK | 0.395778 | 0.807619 | 1.247527 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.400240 | 0.815797 | 1.074167 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.420399 | 0.855212 | 1.352623 | — | — | — |
| windows_random_access_handle.test | LINK | 0.379316 | 0.779535 | 0.972741 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.387572 | 0.835298 | 1.262846 | — | — | — |
| windows_stream_handle.test | LINK | 0.379973 | 0.760139 | 0.977498 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.405353 | 0.837081 | 1.267160 | — | — | — |
| writable_pipe.test | LINK | 0.673056 | 3.171986 | 2.963263 | — | — | — |
| writable_pipe_select.test | LINK | 0.697651 | 3.319563 | 3.146330 | — | — | — |
| write.test | RUN | 2.966055 | 16.150936 | 16.209738 | 0.002686 | 0.002491 | 0.002508 |
| write_select.test | RUN | 2.985332 | 16.208360 | 16.375222 | 0.002697 | 0.002392 | 0.002230 |
| write_at.test | RUN | 2.888180 | 22.781613 | 20.670454 | 0.002854 | 0.002624 | 0.002575 |
| write_at_select.test | RUN | 2.904999 | 22.466889 | 20.871572 | 0.002696 | 0.002106 | 0.002573 |
| any_executor.test | RUN | 1.034275 | 7.525736 | 6.205038 | 0.002605 | 0.002439 | 0.002419 |
| blocking.test | RUN | 2.045467 | 9.289190 | 13.339733 | 0.007424 | 0.006605 | 0.007428 |
| blocking_adaptation.test | RUN | 1.034235 | 4.032318 | 6.032551 | 0.004062 | 0.004140 | 0.003870 |
| context_as.test | RUN | 0.528262 | 2.894637 | 2.028913 | 0.001950 | 0.002043 | 0.001804 |
| executor.test | RUN | 0.144075 | 0.286666 | 0.400765 | 0.001782 | 0.001822 | 0.001632 |
| inline_exception_handling.test | RUN | 2.128840 | 8.868537 | 13.706709 | 0.006866 | 0.004945 | 0.004996 |
| invocable_archetype.test | RUN | 0.154608 | 0.294504 | 0.382972 | 0.001622 | 0.001811 | 0.001632 |
| mapping.test | RUN | 1.980457 | 9.138739 | 12.653743 | 0.005066 | 0.005167 | 0.005136 |
| outstanding_work.test | RUN | 0.929704 | 3.788895 | 5.874661 | 0.004160 | 0.004094 | 0.004145 |
| prefer_only.test | RUN | 0.337680 | 1.487714 | 1.356619 | 0.001777 | 0.001808 | 0.001860 |
| relationship.test | RUN | 0.625934 | 3.168885 | 5.679347 | 0.002899 | 0.002933 | 0.004006 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 1.001×, 0.995× | 0.986× |
| clang | 0.987× | 0.986×, 0.989× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 5 | 0.001555s | 0.001523s | 0.001560s | byte equality observed |
| any_completion_executor_select.test | 7 | 0.001551s | 0.001528s | 0.001560s | byte equality observed |
| any_completion_handler.test | 7 | 0.001246s | 0.001234s | 0.001214s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001252s | 0.001236s | 0.001204s | byte equality observed |
| any_io_executor.test | 9 | 0.001533s | 0.001510s | 0.001566s | byte equality observed |
| any_io_executor_select.test | 5 | 0.001550s | 0.001540s | 0.001532s | byte equality observed |
| append.test | 10 | 0.001194s | 0.001153s | 0.001159s | byte equality observed |
| append_select.test | 9 | 0.001164s | 0.001151s | 0.001162s | byte equality observed |
| as_tuple.test | 8 | 0.001244s | 0.001245s | 0.001243s | byte equality observed |
| as_tuple_select.test | 10 | 0.001202s | 0.001172s | 0.001148s | byte equality observed |
| bind_allocator.test | 1 | 0.001620s | 0.001612s | 0.001682s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001387s | 0.001366s | 0.001313s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001112s | 0.001113s | 0.001112s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001037s | 0.001045s | 0.001032s | byte equality observed |
| bind_executor.test | 1 | 0.001642s | 0.001623s | 0.001610s | byte equality observed |
| bind_executor_select.test | 1 | 0.001896s | 0.001903s | 0.001885s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001068s | 0.001065s | 0.001049s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001058s | 0.001080s | 0.001054s | byte equality observed |
| buffer.test | 10 | 0.001045s | 0.001030s | 0.001048s | byte equality observed |
| buffer_select.test | 10 | 0.001029s | 0.001002s | 0.000995s | byte equality observed |
| buffered_read_stream.test | 9 | 0.001334s | 0.001322s | 0.001335s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001287s | 0.001264s | 0.001257s | byte equality observed |
| buffered_stream.test | 10 | 0.001306s | 0.001311s | 0.001301s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001293s | 0.001280s | 0.001292s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001296s | 0.001295s | 0.001339s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001305s | 0.001287s | 0.001285s | byte equality observed |
| buffers_iterator.test | 10 | 0.000987s | 0.000972s | 0.000976s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000948s | 0.000943s | 0.000946s | byte equality observed |
| cancel_after.test | 1 | 0.003310s | 0.003263s | 0.003260s | byte equality observed |
| cancel_after_select.test | 1 | 0.002801s | 0.002715s | 0.002802s | byte equality observed |
| cancel_at.test | 1 | 0.003471s | 0.003435s | 0.003512s | byte equality observed |
| cancel_at_select.test | 1 | 0.003425s | 0.003306s | 0.003321s | byte equality observed |
| co_composed.test | 10 | 0.000988s | 0.001003s | 0.000991s | byte equality observed |
| co_composed_select.test | 10 | 0.000958s | 0.000960s | 0.000956s | byte equality observed |
| compose.test | 1 | 0.001643s | 0.001670s | 0.001657s | byte equality observed |
| compose_select.test | 1 | 0.001399s | 0.001386s | 0.001381s | byte equality observed |
| composed.test | 1 | 0.001981s | 0.002006s | 0.002029s | byte equality observed |
| composed_select.test | 1 | 0.001490s | 0.001465s | 0.001495s | byte equality observed |
| config.test | 10 | 0.001064s | 0.001083s | 0.001056s | byte equality observed |
| config_select.test | 10 | 0.001056s | 0.001072s | 0.001062s | byte equality observed |
| connect_pipe.test | 10 | 0.001100s | 0.001117s | 0.001093s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001100s | 0.001112s | 0.001073s | byte equality observed |
| consign.test | 10 | 0.001052s | 0.001091s | 0.001055s | byte equality observed |
| consign_select.test | 10 | 0.001010s | 0.001027s | 0.000996s | byte equality observed |
| deadline_timer.test | 1 | 0.002286s | 0.002342s | 0.002319s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002082s | 0.002081s | 0.002146s | byte equality observed |
| deferred.test | 10 | 0.000983s | 0.000962s | 0.000990s | byte equality observed |
| deferred_select.test | 10 | 0.000940s | 0.000910s | 0.000944s | byte equality observed |
| disposition.test | 10 | 0.000986s | 0.000969s | 0.000986s | byte equality observed |
| disposition_select.test | 10 | 0.000982s | 0.000977s | 0.000982s | byte equality observed |
| error.test | 10 | 0.000959s | 0.000966s | 0.000956s | byte equality observed |
| error_select.test | 10 | 0.000968s | 0.000962s | 0.000955s | byte equality observed |
| inline_executor.test | 10 | 0.000979s | 0.000968s | 0.000965s | byte equality observed |
| inline_executor_select.test | 10 | 0.000969s | 0.000967s | 0.000965s | byte equality observed |
| inline_or_executor.test | 10 | 0.000984s | 0.000978s | 0.000965s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000977s | 0.000982s | 0.000967s | byte equality observed |
| io_context.test | 1 | 0.001840s | 0.001834s | 0.001797s | byte equality observed |
| io_context_select.test | 1 | 0.002166s | 0.002191s | 0.002204s | byte equality observed |
| io_context_strand.test | 1 | 0.002215s | 0.002185s | 0.002179s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001976s | 0.001971s | 0.002011s | byte equality observed |
| ip_host_name.test | 10 | 0.000993s | 0.000999s | 0.000987s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000947s | 0.000951s | 0.000930s | byte equality observed |
| ip_icmp.test | 10 | 0.000981s | 0.000984s | 0.000961s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000974s | 0.000982s | 0.000950s | byte equality observed |
| ip_multicast.test | 10 | 0.001054s | 0.001055s | 0.001036s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001039s | 0.001032s | 0.001028s | byte equality observed |
| ip_tcp.test | 10 | 0.001446s | 0.001440s | 0.001442s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001383s | 0.001374s | 0.001376s | byte equality observed |
| ip_udp.test | 10 | 0.001075s | 0.001073s | 0.001060s | byte equality observed |
| ip_udp_select.test | 10 | 0.001061s | 0.001059s | 0.001052s | byte equality observed |
| ip_unicast.test | 10 | 0.001030s | 0.001041s | 0.001022s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001018s | 0.001050s | 0.001001s | byte equality observed |
| ip_v6_only.test | 10 | 0.001035s | 0.001107s | 0.001023s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001043s | 0.001106s | 0.001002s | byte equality observed |
| is_read_buffered.test | 10 | 0.000983s | 0.001007s | 0.000946s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000984s | 0.000985s | 0.000938s | byte equality observed |
| is_write_buffered.test | 10 | 0.000980s | 0.001039s | 0.000938s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000994s | 0.000994s | 0.000936s | byte equality observed |
| prepend.test | 10 | 0.001077s | 0.001076s | 0.001022s | byte equality observed |
| prepend_select.test | 10 | 0.001049s | 0.001061s | 0.001010s | byte equality observed |
| read.test | 10 | 0.001445s | 0.001402s | 0.001410s | byte equality observed |
| read_at.test | 10 | 0.001750s | 0.001844s | 0.001649s | byte equality observed |
| read_at_select.test | 10 | 0.001719s | 0.001824s | 0.001671s | byte equality observed |
| read_select.test | 10 | 0.001468s | 0.001413s | 0.001430s | byte equality observed |
| read_until.test | 10 | 0.001189s | 0.001149s | 0.001153s | byte equality observed |
| read_until_select.test | 10 | 0.001195s | 0.001176s | 0.001192s | byte equality observed |
| recycling_allocator.test | 10 | 0.000994s | 0.000986s | 0.000982s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000997s | 0.000987s | 0.000986s | byte equality observed |
| signal_set.test | 10 | 0.001004s | 0.001036s | 0.001021s | byte equality observed |
| signal_set_select.test | 10 | 0.001022s | 0.001003s | 0.001010s | byte equality observed |
| socket_base.test | 10 | 0.001131s | 0.001147s | 0.001150s | byte equality observed |
| socket_base_select.test | 10 | 0.001100s | 0.001122s | 0.001102s | byte equality observed |
| spawn.test | 10 | 0.001210s | 0.001220s | 0.001211s | byte equality observed |
| spawn_select.test | 10 | 0.001216s | 0.001202s | 0.001197s | byte equality observed |
| static_thread_pool.test | 10 | 0.001027s | 0.000988s | 0.001019s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000975s | 0.000966s | 0.000968s | byte equality observed |
| strand.test | 1 | 0.001901s | 0.001864s | 0.001847s | byte equality observed |
| strand_select.test | 1 | 0.001591s | 0.001562s | 0.001595s | byte equality observed |
| streambuf.test | 10 | 0.001031s | 0.001049s | 0.001028s | byte equality observed |
| streambuf_select.test | 10 | 0.001021s | 0.001028s | 0.000999s | byte equality observed |
| thread_pool.test | 10 | 0.002191s | 0.002177s | 0.002186s | byte equality observed |
| thread_pool_select.test | 10 | 0.002172s | 0.002214s | 0.002177s | byte equality observed |
| write.test | 10 | 0.001522s | 0.001459s | 0.001470s | byte equality observed |
| write_at.test | 10 | 0.001612s | 0.001544s | 0.001575s | byte equality observed |
| write_at_select.test | 10 | 0.001632s | 0.001550s | 0.001573s | byte equality observed |
| write_select.test | 10 | 0.001517s | 0.001435s | 0.001428s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
