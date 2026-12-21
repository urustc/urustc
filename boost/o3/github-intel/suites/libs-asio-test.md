# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.648622 | 3.449174 | 2.952249 | 0.001698 | 0.001890 | 0.001796 |
| any_completion_executor_select.test | RUN | 0.658911 | 3.389497 | 3.109376 | 0.001656 | 0.001996 | 0.001548 |
| any_completion_handler.test | RUN | 0.632593 | 3.129047 | 2.800620 | 0.001357 | 0.001410 | 0.001458 |
| any_completion_handler_select.test | RUN | 0.647509 | 3.245824 | 2.869486 | 0.001607 | 0.001450 | 0.001297 |
| any_io_executor.test | RUN | 0.674299 | 3.678767 | 3.297287 | 0.001636 | 0.001907 | 0.001659 |
| any_io_executor_select.test | RUN | 0.684620 | 3.586514 | 3.389107 | 0.001694 | 0.001638 | 0.001702 |
| append.test | RUN | 0.542396 | 2.888519 | 2.409139 | 0.001163 | 0.001425 | 0.001365 |
| append_select.test | RUN | 0.551539 | 3.027801 | 2.387941 | 0.001472 | 0.001359 | 0.001219 |
| as_tuple.test | RUN | 0.710175 | 3.547966 | 3.440199 | 0.001434 | 0.001414 | 0.001528 |
| as_tuple_select.test | RUN | 0.708536 | 3.454648 | 3.344220 | 0.001398 | 0.001463 | 0.001297 |
| associated_allocator.test | LINK | 0.134028 | 0.291129 | 0.362680 | — | — | — |
| associated_allocator_select.test | LINK | 0.140336 | 0.291132 | 0.360618 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.151002 | 0.309473 | 0.384925 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.152318 | 0.314416 | 0.408340 | — | — | — |
| associated_executor.test | LINK | 0.220380 | 0.543963 | 0.636359 | — | — | — |
| associated_executor_select.test | LINK | 0.215184 | 0.537447 | 0.664529 | — | — | — |
| associated_immediate_executor.test | LINK | 0.198000 | 0.502159 | 0.602598 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.209729 | 0.508352 | 0.581252 | — | — | — |
| associator.test | LINK | 0.108314 | 0.235288 | 0.297712 | — | — | — |
| associator_select.test | LINK | 0.108640 | 0.237152 | 0.294141 | — | — | — |
| awaitable.test | LINK | 0.112852 | 0.235007 | 0.289735 | — | — | — |
| awaitable_select.test | LINK | 0.112462 | 0.231252 | 0.289356 | — | — | — |
| basic_datagram_socket.test | LINK | 0.349896 | 0.764227 | 1.102455 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.355471 | 0.792015 | 1.139544 | — | — | — |
| basic_deadline_timer.test | LINK | 0.412167 | 0.879710 | 1.273461 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.432958 | 0.904416 | 1.310331 | — | — | — |
| basic_file.test | LINK | 0.109287 | 0.235338 | 0.297236 | — | — | — |
| basic_file_select.test | LINK | 0.110500 | 0.236301 | 0.292762 | — | — | — |
| basic_random_access_file.test | LINK | 0.113850 | 0.239042 | 0.297256 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.109590 | 0.230188 | 0.300007 | — | — | — |
| basic_raw_socket.test | LINK | 0.343994 | 0.750520 | 1.116899 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.351293 | 0.783591 | 1.129966 | — | — | — |
| basic_readable_pipe.test | LINK | 0.332377 | 0.729133 | 0.972800 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.345969 | 0.763761 | 1.171153 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.342930 | 0.756593 | 1.100383 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.346994 | 0.779547 | 1.133276 | — | — | — |
| basic_signal_set.test | LINK | 0.319177 | 0.699563 | 0.869994 | — | — | — |
| basic_signal_set_select.test | LINK | 0.338610 | 0.737175 | 1.073793 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.348047 | 0.752352 | 1.109211 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.362680 | 0.782403 | 1.152853 | — | — | — |
| basic_stream_file.test | LINK | 0.110491 | 0.237728 | 0.296794 | — | — | — |
| basic_stream_file_select.test | LINK | 0.111284 | 0.242021 | 0.292660 | — | — | — |
| basic_stream_socket.test | LINK | 0.351420 | 0.767726 | 1.109894 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.356629 | 0.766836 | 1.125287 | — | — | — |
| basic_streambuf.test | LINK | 0.167777 | 0.347421 | 0.429975 | — | — | — |
| basic_streambuf_select.test | LINK | 0.167416 | 0.345143 | 0.430565 | — | — | — |
| basic_waitable_timer.test | LINK | 0.322716 | 0.711488 | 1.040525 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.330728 | 0.740213 | 1.045813 | — | — | — |
| basic_writable_pipe.test | LINK | 0.329838 | 0.730477 | 0.963637 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.354788 | 0.774509 | 1.161876 | — | — | — |
| bind_allocator.test | RUN | 0.583652 | 2.945180 | 2.622924 | 0.001707 | 0.001826 | 0.001635 |
| bind_allocator_select.test | RUN | 0.598436 | 3.022680 | 2.603388 | 0.001263 | 0.001586 | 0.001648 |
| bind_cancellation_slot.test | RUN | 0.590311 | 2.971536 | 2.665239 | 0.000928 | 0.000968 | 0.000919 |
| bind_cancellation_slot_select.test | RUN | 0.591653 | 3.030310 | 2.534416 | 0.001020 | 0.000958 | 0.000956 |
| bind_executor.test | RUN | 0.403015 | 2.036459 | 1.683351 | 0.001774 | 0.001604 | 0.001675 |
| bind_executor_select.test | RUN | 0.407097 | 2.080009 | 1.637179 | 0.001591 | 0.001544 | 0.001410 |
| bind_immediate_executor.test | RUN | 0.301066 | 1.697399 | 1.063518 | 0.001025 | 0.000918 | 0.000988 |
| bind_immediate_executor_select.test | RUN | 0.309225 | 1.657261 | 1.153827 | 0.000987 | 0.000963 | 0.000973 |
| buffer.test | RUN | 0.198064 | 0.691099 | 0.616857 | 0.000981 | 0.000946 | 0.000880 |
| buffer_select.test | RUN | 0.196395 | 0.692466 | 0.625598 | 0.000931 | 0.000910 | 0.000849 |
| buffer_registration.test | LINK | 0.138505 | 0.346416 | 0.361943 | — | — | — |
| buffer_registration_select.test | LINK | 0.140255 | 0.343923 | 0.358501 | — | — | — |
| buffered_read_stream.test | RUN | 0.690248 | 4.399941 | 3.729586 | 0.001317 | 0.001749 | 0.001450 |
| buffered_read_stream_select.test | RUN | 0.709075 | 4.683257 | 3.734075 | 0.001204 | 0.001668 | 0.001621 |
| buffered_stream.test | RUN | 1.005218 | 7.238199 | 6.639294 | 0.001766 | 0.001953 | 0.001646 |
| buffered_stream_select.test | RUN | 1.033930 | 7.216888 | 6.516011 | 0.001787 | 0.001692 | 0.001534 |
| buffered_write_stream.test | RUN | 1.186131 | 6.260505 | 5.670069 | 0.002046 | 0.001622 | 0.001427 |
| buffered_write_stream_select.test | RUN | 1.222968 | 6.297163 | 5.548917 | 0.001848 | 0.001675 | 0.001534 |
| buffers_iterator.test | RUN | 0.298461 | 0.562186 | 0.875346 | 0.001339 | 0.001136 | 0.001254 |
| buffers_iterator_select.test | RUN | 0.294207 | 0.564376 | 0.887631 | 0.001168 | 0.001204 | 0.001247 |
| cancel_after.test | RUN | 0.955032 | 4.872827 | 4.080621 | 0.003525 | 0.003349 | 0.003462 |
| cancel_after_select.test | RUN | 0.959324 | 4.873813 | 4.048973 | 0.003130 | 0.002772 | 0.002949 |
| cancel_at.test | RUN | 0.877945 | 4.451707 | 4.062551 | 0.002993 | 0.002744 | 0.002793 |
| cancel_at_select.test | RUN | 0.810013 | 4.293997 | 4.046663 | 0.003025 | 0.002697 | 0.002907 |
| cancellation_signal.test | LINK | 0.094060 | 0.203799 | 0.233889 | — | — | — |
| cancellation_signal_select.test | LINK | 0.093254 | 0.199309 | 0.241149 | — | — | — |
| cancellation_state.test | LINK | 0.105475 | 0.201707 | 0.375513 | — | — | — |
| cancellation_state_select.test | LINK | 0.120017 | 0.201076 | 0.370171 | — | — | — |
| cancellation_type.test | LINK | 0.100156 | 0.160258 | 0.294626 | — | — | — |
| cancellation_type_select.test | LINK | 0.104167 | 0.163517 | 0.298890 | — | — | — |
| co_composed.test | RUN | 0.106299 | 0.159878 | 0.301107 | 0.001077 | 0.001283 | 0.001222 |
| co_composed_select.test | RUN | 0.107297 | 0.185052 | 0.293215 | 0.001250 | 0.000893 | 0.001079 |
| co_spawn.test | LINK | 0.107818 | 0.219187 | 0.289055 | — | — | — |
| co_spawn_select.test | LINK | 0.110407 | 0.209229 | 0.294400 | — | — | — |
| completion_condition.test | LINK | 0.141304 | 0.324782 | 0.398270 | — | — | — |
| completion_condition_select.test | LINK | 0.142263 | 0.372041 | 0.391063 | — | — | — |
| compose.test | RUN | 0.724832 | 3.746393 | 3.356102 | 0.001816 | 0.001893 | 0.001844 |
| compose_select.test | RUN | 0.733686 | 3.732729 | 3.390261 | 0.001710 | 0.001550 | 0.001799 |
| composed.test | RUN | 0.704870 | 3.715719 | 3.238486 | 0.001429 | 0.001485 | 0.001507 |
| composed_select.test | RUN | 0.698488 | 3.663055 | 3.277125 | 0.001339 | 0.001399 | 0.001344 |
| config.test | RUN | 0.322423 | 2.319665 | 1.384348 | 0.001354 | 0.001296 | 0.001298 |
| config_select.test | RUN | 0.412950 | 2.465067 | 1.548303 | 0.001297 | 0.001318 | 0.001193 |
| connect.test | LINK | 1.289013 | 7.932655 | 6.867560 | — | — | — |
| connect_select.test | LINK | 1.284640 | 7.859447 | 6.909316 | — | — | — |
| connect_pipe.test | RUN | 0.607859 | 2.969327 | 2.539600 | 0.001364 | 0.001400 | 0.001234 |
| connect_pipe_select.test | RUN | 0.625921 | 3.136735 | 2.719481 | 0.001129 | 0.001412 | 0.001358 |
| consign.test | RUN | 0.514171 | 2.929517 | 2.385868 | 0.001355 | 0.001479 | 0.001373 |
| consign_select.test | RUN | 0.526243 | 3.004105 | 2.383037 | 0.001362 | 0.001311 | 0.001171 |
| coroutine.test | LINK | 0.111010 | 0.276951 | 0.326694 | — | — | — |
| coroutine_select.test | LINK | 0.110735 | 0.280716 | 0.332439 | — | — | — |
| deadline_timer.test | RUN | 0.767489 | 3.750439 | 3.418888 | 0.002293 | 0.003142 | 0.002542 |
| deadline_timer_select.test | RUN | 0.784611 | 3.735497 | 3.347580 | 0.002437 | 0.002679 | 0.002972 |
| deferred.test | RUN | 0.116150 | 0.257081 | 0.325691 | 0.001346 | 0.001122 | 0.001137 |
| deferred_select.test | RUN | 0.120774 | 0.261853 | 0.313829 | 0.001302 | 0.001275 | 0.001215 |
| detached.test | LINK | 0.139688 | 0.286958 | 0.355492 | — | — | — |
| detached_select.test | LINK | 0.132751 | 0.284153 | 0.357669 | — | — | — |
| disposition.test | RUN | 0.193731 | 0.710353 | 0.670352 | 0.000934 | 0.001376 | 0.001351 |
| disposition_select.test | RUN | 0.132846 | 0.697781 | 0.661664 | 0.000907 | 0.001266 | 0.001353 |
| error.test | RUN | 0.118350 | 0.676868 | 0.607607 | 0.000920 | 0.001270 | 0.001311 |
| error_select.test | RUN | 0.121791 | 0.669577 | 0.586154 | 0.000891 | 0.001290 | 0.001450 |
| file_base.test | LINK | 0.146464 | 0.549304 | 0.655965 | — | — | — |
| file_base_select.test | LINK | 0.145091 | 0.538240 | 0.537019 | — | — | — |
| fwd_first.test | LINK | 0.339529 | 0.895968 | 1.152876 | — | — | — |
| fwd_last.test | LINK | 0.336015 | 0.773520 | 1.136574 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.123148 | 0.315873 | 0.411159 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.122052 | 0.315287 | 0.404709 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.577195 | 2.997741 | 2.415619 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.567967 | 3.053369 | 2.344605 | — | — | — |
| generic_raw_protocol.test | LINK | 0.576544 | 2.995218 | 2.411626 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.569996 | 3.044691 | 2.336853 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.499833 | 2.542054 | 2.027934 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.525708 | 2.528932 | 2.047059 | — | — | — |
| generic_stream_protocol.test | LINK | 0.530833 | 2.739685 | 2.176033 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.522348 | 2.744645 | 2.205061 | — | — | — |
| high_resolution_timer.test | LINK | 0.217010 | 0.477388 | 0.626549 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.216358 | 0.486344 | 0.646239 | — | — | — |
| immediate.test | LINK | 0.146450 | 0.366791 | 0.389964 | — | — | — |
| immediate_select.test | LINK | 0.143899 | 0.366168 | 0.388412 | — | — | — |
| inline_executor.test | RUN | 0.179711 | 0.575996 | 0.595220 | 0.000951 | 0.000941 | 0.000851 |
| inline_executor_select.test | RUN | 0.181380 | 0.571213 | 0.583760 | 0.000946 | 0.000927 | 0.000823 |
| inline_or_executor.test | RUN | 0.320403 | 1.775589 | 1.199591 | 0.000961 | 0.000957 | 0.000877 |
| inline_or_executor_select.test | RUN | 0.323973 | 1.795587 | 1.273324 | 0.000911 | 0.000976 | 0.000892 |
| io_context.test | RUN | 0.476469 | 2.710411 | 2.060076 | 0.001858 | 0.001857 | 0.001911 |
| io_context_select.test | RUN | 0.476545 | 2.631200 | 2.064751 | 0.001731 | 0.001760 | 0.001560 |
| io_context_strand.test | RUN | 0.429511 | 2.290785 | 1.819968 | 0.001752 | 0.001886 | 0.001715 |
| io_context_strand_select.test | RUN | 0.430744 | 2.268839 | 1.790459 | 0.001569 | 0.001664 | 0.001525 |
| ip_address.test | LINK | 0.153101 | 0.517525 | 0.641368 | — | — | — |
| ip_address_select.test | LINK | 0.154613 | 0.517443 | 0.666839 | — | — | — |
| ip_address_v4.test | LINK | 0.154906 | 0.555887 | 0.904009 | — | — | — |
| ip_address_v4_select.test | LINK | 0.152941 | 0.544445 | 0.908630 | — | — | — |
| ip_address_v6.test | LINK | 0.200535 | 0.728085 | 1.097690 | — | — | — |
| ip_address_v6_select.test | LINK | 0.196303 | 0.715450 | 1.115107 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.126644 | 0.340322 | 0.696949 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.128941 | 0.341650 | 0.708677 | — | — | — |
| ip_basic_resolver.test | LINK | 0.216654 | 0.497318 | 1.049883 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.221547 | 0.543749 | 1.062223 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.072787 | 0.202725 | 0.292547 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.072835 | 0.240044 | 0.295224 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.128938 | 0.501164 | 0.657875 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.131822 | 0.493977 | 0.679674 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.125715 | 0.475391 | 0.660940 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.129224 | 0.481221 | 0.644679 | — | — | — |
| ip_host_name.test | RUN | 0.135696 | 0.665028 | 0.727486 | 0.000910 | 0.001227 | 0.001120 |
| ip_host_name_select.test | RUN | 0.136748 | 0.649768 | 0.746843 | 0.000879 | 0.001311 | 0.001157 |
| ip_icmp.test | RUN | 0.714156 | 6.443308 | 4.919066 | 0.000983 | 0.001415 | 0.001297 |
| ip_icmp_select.test | RUN | 0.716548 | 6.443827 | 4.888348 | 0.000902 | 0.001459 | 0.001243 |
| ip_multicast.test | RUN | 0.410351 | 3.142763 | 2.737960 | 0.001077 | 0.001307 | 0.001331 |
| ip_multicast_select.test | RUN | 0.409679 | 3.136800 | 2.747973 | 0.001083 | 0.001451 | 0.001283 |
| ip_resolver_query_base.test | LINK | 0.085962 | 0.265554 | 0.313828 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.085284 | 0.261034 | 0.308163 | — | — | — |
| ip_tcp.test | RUN | 1.080598 | 9.463424 | 7.677375 | 0.001295 | 0.001847 | 0.001638 |
| ip_tcp_select.test | RUN | 1.085039 | 9.762496 | 7.356853 | 0.001228 | 0.001929 | 0.001752 |
| ip_udp.test | RUN | 0.764162 | 6.776530 | 5.280400 | 0.001093 | 0.001493 | 0.001307 |
| ip_udp_select.test | RUN | 0.750732 | 6.791315 | 5.098930 | 0.001061 | 0.001416 | 0.001449 |
| ip_unicast.test | RUN | 0.372433 | 2.876467 | 2.436500 | 0.001069 | 0.001426 | 0.001240 |
| ip_unicast_select.test | RUN | 0.374704 | 2.895475 | 2.368884 | 0.001000 | 0.001507 | 0.001105 |
| ip_v6_only.test | RUN | 0.381002 | 2.994735 | 2.479745 | 0.001000 | 0.001505 | 0.001211 |
| ip_v6_only_select.test | RUN | 0.381635 | 3.021505 | 2.506012 | 0.000966 | 0.001392 | 0.001288 |
| is_read_buffered.test | RUN | 0.253498 | 0.872189 | 1.302025 | 0.000903 | 0.001279 | 0.001062 |
| is_read_buffered_select.test | RUN | 0.261112 | 0.885017 | 1.291008 | 0.000896 | 0.001280 | 0.001022 |
| is_write_buffered.test | RUN | 0.255316 | 0.863592 | 1.240372 | 0.000907 | 0.001326 | 0.001073 |
| is_write_buffered_select.test | RUN | 0.261005 | 0.883548 | 1.269949 | 0.000909 | 0.001251 | 0.001054 |
| local_basic_endpoint.test | LINK | 0.127544 | 0.477930 | 0.658085 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.129082 | 0.488894 | 0.643039 | — | — | — |
| local_connect_pair.test | LINK | 0.345478 | 2.875233 | 2.253519 | — | — | — |
| local_connect_pair_select.test | LINK | 0.354523 | 2.880204 | 2.217170 | — | — | — |
| local_datagram_protocol.test | LINK | 0.485627 | 3.858365 | 3.252018 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.492965 | 3.851841 | 3.165974 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.497713 | 3.723853 | 3.114564 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.501944 | 3.834886 | 3.115921 | — | — | — |
| local_stream_protocol.test | LINK | 0.457322 | 3.579503 | 3.010026 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.468780 | 3.569322 | 2.984483 | — | — | — |
| placeholders.test | LINK | 0.079850 | 0.259321 | 0.308254 | — | — | — |
| placeholders_select.test | LINK | 0.082812 | 0.262954 | 0.303143 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.224907 | 0.723116 | 0.949668 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.234343 | 0.772944 | 1.132052 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.222257 | 0.742233 | 0.945423 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.233676 | 0.763909 | 1.168253 | — | — | — |
| posix_descriptor_base.test | LINK | 0.085615 | 0.273154 | 0.306269 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.088317 | 0.268683 | 0.300645 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.460165 | 3.629229 | 3.081394 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.507978 | 3.723918 | 3.064260 | — | — | — |
| prepend.test | RUN | 0.528971 | 2.921124 | 2.353697 | 0.001369 | 0.001417 | 0.001236 |
| prepend_select.test | RUN | 0.537460 | 2.968201 | 2.417192 | 0.001242 | 0.001431 | 0.001298 |
| random_access_file.test | LINK | 0.293837 | 0.667269 | 0.768370 | — | — | — |
| random_access_file_select.test | LINK | 0.315445 | 0.698848 | 0.974416 | — | — | — |
| read.test | RUN | 2.842193 | 18.398050 | 13.816504 | 0.001921 | 0.001964 | 0.001779 |
| read_select.test | RUN | 2.887253 | 18.728067 | 13.585823 | 0.001968 | 0.001884 | 0.001595 |
| read_at.test | RUN | 2.779275 | 24.410235 | 18.061961 | 0.002238 | 0.002134 | 0.002053 |
| read_at_select.test | RUN | 2.754515 | 23.910682 | 18.625141 | 0.002152 | 0.002222 | 0.001961 |
| read_until.test | RUN | 1.210018 | 7.276224 | 5.048469 | 0.001418 | 0.001741 | 0.001297 |
| read_until_select.test | RUN | 1.221576 | 7.341709 | 5.254934 | 0.001406 | 0.001477 | 0.001303 |
| readable_pipe.test | LINK | 0.554983 | 2.991507 | 2.357439 | — | — | — |
| readable_pipe_select.test | LINK | 0.573550 | 3.185719 | 2.516716 | — | — | — |
| recycling_allocator.test | RUN | 0.164279 | 0.415790 | 0.461519 | 0.001219 | 0.001340 | 0.001216 |
| recycling_allocator_select.test | RUN | 0.163908 | 0.420432 | 0.469246 | 0.001223 | 0.001318 | 0.001216 |
| redirect_disposition.test | LINK | 0.733718 | 4.162083 | 3.597800 | — | — | — |
| redirect_disposition_select.test | LINK | 0.737609 | 4.170920 | 3.574986 | — | — | — |
| redirect_error.test | LINK | 0.669861 | 3.433561 | 3.098858 | — | — | — |
| redirect_error_select.test | LINK | 0.668207 | 3.460495 | 3.092447 | — | — | — |
| registered_buffer.test | LINK | 0.160023 | 0.334518 | 0.413575 | — | — | — |
| registered_buffer_select.test | LINK | 0.155841 | 0.342152 | 0.416479 | — | — | — |
| signal_set.test | RUN | 0.532481 | 2.868111 | 2.203318 | 0.001308 | 0.001513 | 0.001094 |
| signal_set_select.test | RUN | 0.553040 | 3.005629 | 2.454452 | 0.001363 | 0.001494 | 0.001147 |
| signal_set_base.test | LINK | 0.125223 | 0.263746 | 0.308610 | — | — | — |
| signal_set_base_select.test | LINK | 0.122589 | 0.267508 | 0.308042 | — | — | — |
| socket_base.test | RUN | 0.701780 | 4.264415 | 3.416763 | 0.001440 | 0.001678 | 0.001140 |
| socket_base_select.test | RUN | 0.713048 | 4.204726 | 3.337026 | 0.001501 | 0.001370 | 0.001214 |
| spawn.test | RUN | 1.172199 | 7.002890 | 5.774150 | 0.001565 | 0.001477 | 0.001694 |
| spawn_select.test | RUN | 1.172528 | 6.944653 | 5.884482 | 0.001645 | 0.001525 | 0.001351 |
| static_thread_pool.test | RUN | 0.288898 | 0.646617 | 0.768883 | 0.001179 | 0.001198 | 0.001146 |
| static_thread_pool_select.test | RUN | 0.297577 | 0.696734 | 0.971879 | 0.001140 | 0.001178 | 0.001115 |
| steady_timer.test | LINK | 0.327319 | 0.723869 | 1.067626 | — | — | — |
| steady_timer_select.test | LINK | 0.327696 | 0.752816 | 1.068755 | — | — | — |
| strand.test | RUN | 0.740292 | 3.954351 | 3.505284 | 0.002187 | 0.001996 | 0.001773 |
| strand_select.test | RUN | 0.755606 | 3.898479 | 3.419377 | 0.001463 | 0.001944 | 0.001454 |
| stream_file.test | LINK | 0.296230 | 0.656774 | 0.803787 | — | — | — |
| stream_file_select.test | LINK | 0.311153 | 0.684060 | 0.991828 | — | — | — |
| streambuf.test | RUN | 0.190134 | 0.369715 | 0.540364 | 0.001010 | 0.000913 | 0.001015 |
| streambuf_select.test | RUN | 0.171004 | 0.362919 | 0.515319 | 0.000888 | 0.000894 | 0.000881 |
| system_timer.test | LINK | 0.471604 | 2.515683 | 2.149732 | — | — | — |
| system_timer_select.test | LINK | 0.470758 | 2.455451 | 1.962282 | — | — | — |
| system_context.test | LINK | 0.200720 | 0.425914 | 0.464785 | — | — | — |
| system_context_select.test | LINK | 0.203420 | 0.448602 | 0.571080 | — | — | — |
| system_executor.test | LINK | 0.274150 | 1.433361 | 0.946476 | — | — | — |
| system_executor_select.test | LINK | 0.275177 | 1.382437 | 1.031865 | — | — | — |
| this_coro.test | LINK | 0.074858 | 0.159858 | 0.178341 | — | — | — |
| this_coro_select.test | LINK | 0.072056 | 0.157970 | 0.182653 | — | — | — |
| thread_pool.test | RUN | 0.323718 | 1.835018 | 1.219770 | 0.001704 | 0.001624 | 0.001475 |
| thread_pool_select.test | RUN | 0.328369 | 1.869372 | 1.330920 | 0.001628 | 0.001507 | 0.001478 |
| time_traits.test | LINK | 0.167904 | 0.333008 | 0.368193 | — | — | — |
| time_traits_select.test | LINK | 0.164480 | 0.330091 | 0.372858 | — | — | — |
| ts_buffer.test | LINK | 0.159507 | 0.532842 | 0.388954 | — | — | — |
| ts_buffer_select.test | LINK | 0.156741 | 0.557128 | 0.396680 | — | — | — |
| ts_executor.test | LINK | 0.230452 | 0.787743 | 0.607548 | — | — | — |
| ts_executor_select.test | LINK | 0.237505 | 0.831109 | 0.746364 | — | — | — |
| ts_internet.test | LINK | 0.252866 | 0.854345 | 0.800068 | — | — | — |
| ts_internet_select.test | LINK | 0.254501 | 0.853517 | 1.015644 | — | — | — |
| ts_io_context.test | LINK | 0.203921 | 0.652617 | 0.750981 | — | — | — |
| ts_io_context_select.test | LINK | 0.207256 | 0.698762 | 0.965982 | — | — | — |
| ts_net.test | LINK | 0.301363 | 1.023336 | 1.515898 | — | — | — |
| ts_net_select.test | LINK | 0.302095 | 1.033289 | 1.561206 | — | — | — |
| ts_netfwd.test | LINK | 0.307313 | 1.021415 | 1.530596 | — | — | — |
| ts_netfwd_select.test | LINK | 0.301476 | 1.055433 | 1.571314 | — | — | — |
| ts_socket.test | LINK | 0.247049 | 0.811575 | 1.165521 | — | — | — |
| ts_socket_select.test | LINK | 0.248944 | 0.813035 | 1.192273 | — | — | — |
| ts_timer.test | LINK | 0.218553 | 0.721370 | 1.007126 | — | — | — |
| ts_timer_select.test | LINK | 0.220357 | 0.752048 | 1.053804 | — | — | — |
| use_awaitable.test | LINK | 0.070680 | 0.242137 | 0.287005 | — | — | — |
| use_awaitable_select.test | LINK | 0.071945 | 0.245136 | 0.286745 | — | — | — |
| wait_traits.test | LINK | 0.073397 | 0.246659 | 0.285447 | — | — | — |
| wait_traits_select.test | LINK | 0.072352 | 0.242374 | 0.290750 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.071122 | 0.248348 | 0.291006 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.070118 | 0.238020 | 0.285622 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.071631 | 0.246617 | 0.283239 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.072747 | 0.238338 | 0.286927 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.073051 | 0.242740 | 0.272323 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.073410 | 0.239699 | 0.289735 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.073411 | 0.237831 | 0.291657 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.072860 | 0.244735 | 0.281441 | — | — | — |
| windows_object_handle.test | LINK | 0.204944 | 0.673247 | 0.773660 | — | — | — |
| windows_object_handle_select.test | LINK | 0.210278 | 0.703103 | 0.971926 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.211325 | 0.703671 | 0.834415 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.220503 | 0.744977 | 1.034270 | — | — | — |
| windows_random_access_handle.test | LINK | 0.205416 | 0.664461 | 0.786116 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.211888 | 0.707344 | 0.950783 | — | — | — |
| windows_stream_handle.test | LINK | 0.203710 | 0.669854 | 0.776390 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.210121 | 0.713796 | 0.957267 | — | — | — |
| writable_pipe.test | LINK | 0.400631 | 2.902389 | 2.463966 | — | — | — |
| writable_pipe_select.test | LINK | 0.418450 | 3.042877 | 2.580139 | — | — | — |
| write.test | RUN | 2.722567 | 15.245920 | 13.199444 | 0.001950 | 0.001265 | 0.001629 |
| write_select.test | RUN | 2.736800 | 15.131471 | 13.442343 | 0.001855 | 0.001583 | 0.001714 |
| write_at.test | RUN | 2.701980 | 20.512173 | 17.064458 | 0.001995 | 0.002029 | 0.001836 |
| write_at_select.test | RUN | 2.720494 | 20.400521 | 17.253748 | 0.001979 | 0.001830 | 0.001840 |
| any_executor.test | RUN | 0.926039 | 6.529816 | 5.624578 | 0.001891 | 0.001994 | 0.001770 |
| blocking.test | RUN | 1.570218 | 8.932202 | 11.352858 | 0.003309 | 0.003189 | 0.003232 |
| blocking_adaptation.test | RUN | 0.810380 | 3.805578 | 5.083423 | 0.002105 | 0.002175 | 0.001950 |
| context_as.test | RUN | 0.462174 | 2.686871 | 1.741592 | 0.001412 | 0.001399 | 0.001428 |
| executor.test | RUN | 0.114173 | 0.243639 | 0.304337 | 0.001193 | 0.001171 | 0.001208 |
| inline_exception_handling.test | RUN | 1.438745 | 8.192229 | 11.147039 | 0.002259 | 0.002382 | 0.002313 |
| invocable_archetype.test | RUN | 0.111707 | 0.234752 | 0.293367 | 0.001311 | 0.001185 | 0.001206 |
| mapping.test | RUN | 1.606362 | 8.378812 | 11.223208 | 0.002371 | 0.002422 | 0.002442 |
| outstanding_work.test | RUN | 0.731961 | 3.523543 | 4.875203 | 0.002064 | 0.002078 | 0.002012 |
| prefer_only.test | RUN | 0.256025 | 1.416566 | 1.074336 | 0.001322 | 0.001243 | 0.001206 |
| relationship.test | RUN | 0.585136 | 3.492921 | 4.114452 | 0.001466 | 0.002118 | 0.001488 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 0.996×, 1.009× | 0.996× |
| clang | 0.997× | 1.008×, 0.986× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 2 | 0.001236s | 0.001207s | 0.001307s | byte equality observed |
| any_completion_executor_select.test | 8 | 0.001210s | 0.001208s | 0.001208s | byte equality observed |
| any_completion_handler.test | 10 | 0.001022s | 0.001019s | 0.000990s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001012s | 0.001018s | 0.001010s | byte equality observed |
| any_io_executor.test | 5 | 0.001215s | 0.001202s | 0.001211s | byte equality observed |
| any_io_executor_select.test | 3 | 0.001208s | 0.001230s | 0.001190s | byte equality observed |
| append.test | 10 | 0.000972s | 0.000975s | 0.000973s | byte equality observed |
| append_select.test | 10 | 0.000944s | 0.000958s | 0.000959s | byte equality observed |
| as_tuple.test | 10 | 0.001020s | 0.001027s | 0.001021s | byte equality observed |
| as_tuple_select.test | 10 | 0.000968s | 0.000987s | 0.000964s | byte equality observed |
| bind_allocator.test | 1 | 0.001463s | 0.001437s | 0.001518s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001223s | 0.001203s | 0.001241s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000872s | 0.000910s | 0.000905s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000798s | 0.000812s | 0.000797s | byte equality observed |
| bind_executor.test | 1 | 0.001508s | 0.001489s | 0.001486s | byte equality observed |
| bind_executor_select.test | 1 | 0.001709s | 0.001727s | 0.001726s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000930s | 0.000935s | 0.000893s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000891s | 0.000877s | 0.000871s | byte equality observed |
| buffer.test | 10 | 0.000805s | 0.000822s | 0.000852s | byte equality observed |
| buffer_select.test | 10 | 0.000821s | 0.000826s | 0.000840s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001016s | 0.001007s | 0.000993s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001002s | 0.000992s | 0.000982s | byte equality observed |
| buffered_stream.test | 10 | 0.000990s | 0.000993s | 0.001014s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001008s | 0.000989s | 0.000989s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001003s | 0.001022s | 0.001010s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000999s | 0.000991s | 0.000998s | byte equality observed |
| buffers_iterator.test | 10 | 0.000810s | 0.000800s | 0.000830s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000778s | 0.000795s | 0.000810s | byte equality observed |
| cancel_after.test | 1 | 0.003159s | 0.003242s | 0.003398s | byte equality observed |
| cancel_after_select.test | 1 | 0.002711s | 0.002729s | 0.002729s | byte equality observed |
| cancel_at.test | 1 | 0.003364s | 0.003392s | 0.003340s | byte equality observed |
| cancel_at_select.test | 1 | 0.003260s | 0.003396s | 0.003300s | byte equality observed |
| co_composed.test | 10 | 0.000863s | 0.000862s | 0.000841s | byte equality observed |
| co_composed_select.test | 10 | 0.000774s | 0.000824s | 0.000779s | byte equality observed |
| compose.test | 1 | 0.001442s | 0.001505s | 0.001445s | byte equality observed |
| compose_select.test | 1 | 0.001266s | 0.001198s | 0.001226s | byte equality observed |
| composed.test | 1 | 0.001765s | 0.001788s | 0.001778s | byte equality observed |
| composed_select.test | 1 | 0.001389s | 0.001414s | 0.001361s | byte equality observed |
| config.test | 10 | 0.000899s | 0.000937s | 0.000888s | byte equality observed |
| config_select.test | 10 | 0.000885s | 0.000862s | 0.000839s | byte equality observed |
| connect_pipe.test | 10 | 0.000874s | 0.000881s | 0.000862s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000857s | 0.000882s | 0.000870s | byte equality observed |
| consign.test | 10 | 0.000857s | 0.000876s | 0.000849s | byte equality observed |
| consign_select.test | 10 | 0.000819s | 0.000858s | 0.000853s | byte equality observed |
| deadline_timer.test | 1 | 0.002276s | 0.002309s | 0.002262s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001979s | 0.001851s | 0.001958s | byte equality observed |
| deferred.test | 10 | 0.000821s | 0.000827s | 0.000842s | byte equality observed |
| deferred_select.test | 10 | 0.000742s | 0.000728s | 0.000749s | byte equality observed |
| disposition.test | 10 | 0.000783s | 0.000788s | 0.000770s | byte equality observed |
| disposition_select.test | 10 | 0.000776s | 0.000781s | 0.000779s | byte equality observed |
| error.test | 10 | 0.000757s | 0.000764s | 0.000746s | byte equality observed |
| error_select.test | 10 | 0.000764s | 0.000762s | 0.000750s | byte equality observed |
| inline_executor.test | 10 | 0.000766s | 0.000761s | 0.000741s | byte equality observed |
| inline_executor_select.test | 10 | 0.000769s | 0.000762s | 0.000748s | byte equality observed |
| inline_or_executor.test | 10 | 0.000775s | 0.000770s | 0.000759s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000766s | 0.000775s | 0.000766s | byte equality observed |
| io_context.test | 1 | 0.001801s | 0.001736s | 0.001832s | byte equality observed |
| io_context_select.test | 1 | 0.002135s | 0.002061s | 0.002126s | byte equality observed |
| io_context_strand.test | 1 | 0.002074s | 0.002096s | 0.002156s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001766s | 0.001750s | 0.001805s | byte equality observed |
| ip_host_name.test | 10 | 0.000853s | 0.000837s | 0.000822s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000747s | 0.000739s | 0.000736s | byte equality observed |
| ip_icmp.test | 10 | 0.000773s | 0.000778s | 0.000752s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000774s | 0.000768s | 0.000763s | byte equality observed |
| ip_multicast.test | 10 | 0.000841s | 0.000845s | 0.000851s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000825s | 0.000818s | 0.000818s | byte equality observed |
| ip_tcp.test | 10 | 0.001041s | 0.001040s | 0.001027s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001001s | 0.001007s | 0.000999s | byte equality observed |
| ip_udp.test | 10 | 0.000853s | 0.000861s | 0.000850s | byte equality observed |
| ip_udp_select.test | 10 | 0.000836s | 0.000843s | 0.000835s | byte equality observed |
| ip_unicast.test | 10 | 0.000805s | 0.000806s | 0.000802s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000796s | 0.000803s | 0.000795s | byte equality observed |
| ip_v6_only.test | 10 | 0.000800s | 0.000815s | 0.000803s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000794s | 0.000797s | 0.000786s | byte equality observed |
| is_read_buffered.test | 10 | 0.000748s | 0.000740s | 0.000743s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000739s | 0.000739s | 0.000742s | byte equality observed |
| is_write_buffered.test | 10 | 0.000740s | 0.000724s | 0.000731s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000729s | 0.000751s | 0.000734s | byte equality observed |
| prepend.test | 10 | 0.000796s | 0.000818s | 0.000796s | byte equality observed |
| prepend_select.test | 10 | 0.000773s | 0.000799s | 0.000786s | byte equality observed |
| read.test | 10 | 0.001123s | 0.001126s | 0.001062s | byte equality observed |
| read_at.test | 10 | 0.001333s | 0.001445s | 0.001306s | byte equality observed |
| read_at_select.test | 10 | 0.001344s | 0.001434s | 0.001308s | byte equality observed |
| read_select.test | 10 | 0.001163s | 0.001137s | 0.001060s | byte equality observed |
| read_until.test | 10 | 0.000973s | 0.000949s | 0.000888s | byte equality observed |
| read_until_select.test | 10 | 0.000963s | 0.000956s | 0.000874s | byte equality observed |
| recycling_allocator.test | 10 | 0.000799s | 0.000782s | 0.000755s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000798s | 0.000813s | 0.000798s | byte equality observed |
| signal_set.test | 10 | 0.000830s | 0.000812s | 0.000822s | byte equality observed |
| signal_set_select.test | 10 | 0.000819s | 0.000848s | 0.000810s | byte equality observed |
| socket_base.test | 10 | 0.000899s | 0.000898s | 0.000906s | byte equality observed |
| socket_base_select.test | 10 | 0.000882s | 0.000901s | 0.000884s | byte equality observed |
| spawn.test | 10 | 0.000975s | 0.000964s | 0.000986s | byte equality observed |
| spawn_select.test | 10 | 0.000970s | 0.000960s | 0.000985s | byte equality observed |
| static_thread_pool.test | 10 | 0.000809s | 0.000783s | 0.000802s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000790s | 0.000781s | 0.000750s | byte equality observed |
| strand.test | 1 | 0.001749s | 0.001669s | 0.001673s | byte equality observed |
| strand_select.test | 1 | 0.001438s | 0.001407s | 0.001458s | byte equality observed |
| streambuf.test | 10 | 0.000889s | 0.000884s | 0.000859s | byte equality observed |
| streambuf_select.test | 10 | 0.000835s | 0.000826s | 0.000828s | byte equality observed |
| thread_pool.test | 10 | 0.001529s | 0.001577s | 0.001572s | byte equality observed |
| thread_pool_select.test | 10 | 0.001509s | 0.001562s | 0.001550s | byte equality observed |
| write.test | 10 | 0.001216s | 0.001167s | 0.001155s | byte equality observed |
| write_at.test | 10 | 0.001322s | 0.001292s | 0.001252s | byte equality observed |
| write_at_select.test | 10 | 0.001319s | 0.001295s | 0.001272s | byte equality observed |
| write_select.test | 10 | 0.001206s | 0.001154s | 0.001144s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
