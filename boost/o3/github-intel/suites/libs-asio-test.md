# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.527573 | 3.441998 | 2.923028 | 0.001706 | 0.001750 | 0.001565 |
| any_completion_executor_select.test | RUN | 0.536360 | 3.387253 | 3.134810 | 0.001686 | 0.001536 | 0.002060 |
| any_completion_handler.test | RUN | 0.586513 | 3.170201 | 2.703145 | 0.001339 | 0.001587 | 0.001401 |
| any_completion_handler_select.test | RUN | 0.599089 | 3.194424 | 2.888342 | 0.001472 | 0.001343 | 0.001476 |
| any_io_executor.test | RUN | 0.548014 | 3.644536 | 3.241371 | 0.001504 | 0.001935 | 0.001880 |
| any_io_executor_select.test | RUN | 0.556324 | 3.597595 | 3.440398 | 0.001958 | 0.001827 | 0.001901 |
| append.test | RUN | 0.495503 | 2.958869 | 2.428028 | 0.001288 | 0.001366 | 0.001219 |
| append_select.test | RUN | 0.518444 | 2.954514 | 2.419744 | 0.001392 | 0.001362 | 0.001268 |
| as_tuple.test | RUN | 0.662364 | 3.549563 | 3.364087 | 0.001463 | 0.001457 | 0.001393 |
| as_tuple_select.test | RUN | 0.663513 | 3.517466 | 3.391410 | 0.001342 | 0.001333 | 0.001256 |
| associated_allocator.test | LINK | 0.128333 | 0.278340 | 0.352890 | — | — | — |
| associated_allocator_select.test | LINK | 0.128567 | 0.278221 | 0.361713 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.141010 | 0.304499 | 0.392128 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.144700 | 0.302265 | 0.404574 | — | — | — |
| associated_executor.test | LINK | 0.206731 | 0.535410 | 0.652444 | — | — | — |
| associated_executor_select.test | LINK | 0.208350 | 0.534200 | 0.634881 | — | — | — |
| associated_immediate_executor.test | LINK | 0.185963 | 0.498990 | 0.596379 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.187152 | 0.498462 | 0.559317 | — | — | — |
| associator.test | LINK | 0.101953 | 0.235033 | 0.302321 | — | — | — |
| associator_select.test | LINK | 0.103029 | 0.236365 | 0.292048 | — | — | — |
| awaitable.test | LINK | 0.102818 | 0.238346 | 0.297146 | — | — | — |
| awaitable_select.test | LINK | 0.107361 | 0.235333 | 0.292030 | — | — | — |
| basic_datagram_socket.test | LINK | 0.328211 | 0.756317 | 1.111619 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.334031 | 0.788348 | 1.140166 | — | — | — |
| basic_deadline_timer.test | LINK | 0.387572 | 0.886225 | 1.269910 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.395851 | 0.922433 | 1.286470 | — | — | — |
| basic_file.test | LINK | 0.103044 | 0.235310 | 0.294951 | — | — | — |
| basic_file_select.test | LINK | 0.103286 | 0.243374 | 0.292830 | — | — | — |
| basic_random_access_file.test | LINK | 0.100147 | 0.240081 | 0.280651 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.101480 | 0.241707 | 0.296230 | — | — | — |
| basic_raw_socket.test | LINK | 0.326056 | 0.766011 | 1.140725 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.335035 | 0.773011 | 1.160446 | — | — | — |
| basic_readable_pipe.test | LINK | 0.311756 | 0.724925 | 0.980683 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.325179 | 0.776210 | 1.200233 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.328382 | 0.764016 | 1.119620 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.338222 | 0.765661 | 1.145577 | — | — | — |
| basic_signal_set.test | LINK | 0.305900 | 0.699034 | 0.884113 | — | — | — |
| basic_signal_set_select.test | LINK | 0.318727 | 0.748643 | 1.089302 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.330943 | 0.764461 | 1.122598 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.331950 | 0.769238 | 1.145840 | — | — | — |
| basic_stream_file.test | LINK | 0.101794 | 0.238054 | 0.293555 | — | — | — |
| basic_stream_file_select.test | LINK | 0.101317 | 0.239867 | 0.296330 | — | — | — |
| basic_stream_socket.test | LINK | 0.323105 | 0.752765 | 1.114629 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.334321 | 0.781111 | 1.152925 | — | — | — |
| basic_streambuf.test | LINK | 0.151944 | 0.343298 | 0.428825 | — | — | — |
| basic_streambuf_select.test | LINK | 0.157229 | 0.345094 | 0.429499 | — | — | — |
| basic_waitable_timer.test | LINK | 0.310819 | 0.708380 | 1.031480 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.311212 | 0.730669 | 1.066269 | — | — | — |
| basic_writable_pipe.test | LINK | 0.315187 | 0.725864 | 0.960469 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.327430 | 0.762187 | 1.225676 | — | — | — |
| bind_allocator.test | RUN | 0.543267 | 2.903406 | 2.602951 | 0.001688 | 0.001710 | 0.001538 |
| bind_allocator_select.test | RUN | 0.556757 | 2.973260 | 2.654016 | 0.001144 | 0.001633 | 0.001751 |
| bind_cancellation_slot.test | RUN | 0.554528 | 2.980724 | 2.654052 | 0.000928 | 0.000961 | 0.000992 |
| bind_cancellation_slot_select.test | RUN | 0.566534 | 2.990032 | 2.550841 | 0.000883 | 0.000934 | 0.000990 |
| bind_executor.test | RUN | 0.372529 | 2.030236 | 1.677578 | 0.001540 | 0.001579 | 0.001650 |
| bind_executor_select.test | RUN | 0.383904 | 2.053906 | 1.674325 | 0.001349 | 0.001446 | 0.001508 |
| bind_immediate_executor.test | RUN | 0.281503 | 1.666109 | 1.071259 | 0.000944 | 0.000950 | 0.000909 |
| bind_immediate_executor_select.test | RUN | 0.291930 | 1.630669 | 1.175110 | 0.000880 | 0.000922 | 0.000929 |
| buffer.test | RUN | 0.168133 | 0.686689 | 0.620869 | 0.000886 | 0.000934 | 0.000899 |
| buffer_select.test | RUN | 0.164237 | 0.679601 | 0.619643 | 0.000910 | 0.000897 | 0.000924 |
| buffer_registration.test | LINK | 0.132117 | 0.342210 | 0.366020 | — | — | — |
| buffer_registration_select.test | LINK | 0.130956 | 0.336725 | 0.363118 | — | — | — |
| buffered_read_stream.test | RUN | 0.631627 | 4.517739 | 3.578825 | 0.001184 | 0.001694 | 0.001696 |
| buffered_read_stream_select.test | RUN | 0.642896 | 4.599042 | 3.802434 | 0.001062 | 0.001480 | 0.001529 |
| buffered_stream.test | RUN | 0.857094 | 7.155260 | 6.613712 | 0.001595 | 0.001733 | 0.001595 |
| buffered_stream_select.test | RUN | 0.859729 | 7.242966 | 6.416558 | 0.001533 | 0.001719 | 0.001686 |
| buffered_write_stream.test | RUN | 1.051094 | 6.292319 | 5.621835 | 0.001569 | 0.001735 | 0.001476 |
| buffered_write_stream_select.test | RUN | 1.086093 | 6.313816 | 5.403777 | 0.001536 | 0.001552 | 0.001725 |
| buffers_iterator.test | RUN | 0.310080 | 0.547252 | 0.895154 | 0.001236 | 0.001323 | 0.001282 |
| buffers_iterator_select.test | RUN | 0.302836 | 0.549455 | 0.901510 | 0.001121 | 0.001191 | 0.001340 |
| cancel_after.test | RUN | 0.887206 | 4.821915 | 4.152403 | 0.003004 | 0.003387 | 0.003693 |
| cancel_after_select.test | RUN | 0.887745 | 4.819498 | 4.073655 | 0.002392 | 0.002964 | 0.003249 |
| cancel_at.test | RUN | 0.754450 | 4.286026 | 4.120263 | 0.002841 | 0.002664 | 0.003138 |
| cancel_at_select.test | RUN | 0.740306 | 4.269851 | 4.070555 | 0.002382 | 0.002610 | 0.002996 |
| cancellation_signal.test | LINK | 0.093710 | 0.199713 | 0.299181 | — | — | — |
| cancellation_signal_select.test | LINK | 0.092149 | 0.199488 | 0.380411 | — | — | — |
| cancellation_state.test | LINK | 0.089872 | 0.198466 | 0.367390 | — | — | — |
| cancellation_state_select.test | LINK | 0.092410 | 0.202635 | 0.365024 | — | — | — |
| cancellation_type.test | LINK | 0.101017 | 0.155688 | 0.295691 | — | — | — |
| cancellation_type_select.test | LINK | 0.106548 | 0.156909 | 0.289101 | — | — | — |
| co_composed.test | RUN | 0.101873 | 0.156454 | 0.288784 | 0.001192 | 0.001271 | 0.001150 |
| co_composed_select.test | RUN | 0.103027 | 0.160740 | 0.289476 | 0.001139 | 0.001308 | 0.001172 |
| co_spawn.test | LINK | 0.107614 | 0.179277 | 0.289056 | — | — | — |
| co_spawn_select.test | LINK | 0.102654 | 0.220945 | 0.285645 | — | — | — |
| completion_condition.test | LINK | 0.137512 | 0.361607 | 0.400137 | — | — | — |
| completion_condition_select.test | LINK | 0.135381 | 0.364047 | 0.405414 | — | — | — |
| compose.test | RUN | 0.682405 | 3.758515 | 3.324796 | 0.001781 | 0.001494 | 0.001909 |
| compose_select.test | RUN | 0.685610 | 3.683958 | 3.327295 | 0.001420 | 0.001392 | 0.001669 |
| composed.test | RUN | 0.672296 | 3.665320 | 3.281918 | 0.001367 | 0.001405 | 0.001571 |
| composed_select.test | RUN | 0.678562 | 3.653569 | 3.260964 | 0.001262 | 0.001333 | 0.001454 |
| config.test | RUN | 0.350594 | 2.310310 | 1.441603 | 0.001410 | 0.001429 | 0.001431 |
| config_select.test | RUN | 0.392806 | 2.511167 | 1.736780 | 0.001362 | 0.001450 | 0.001320 |
| connect.test | LINK | 1.089282 | 7.933048 | 7.037434 | — | — | — |
| connect_select.test | LINK | 1.085792 | 7.834046 | 7.129677 | — | — | — |
| connect_pipe.test | RUN | 0.583151 | 2.948383 | 2.642127 | 0.001277 | 0.001454 | 0.001428 |
| connect_pipe_select.test | RUN | 0.606338 | 3.098979 | 2.797936 | 0.001400 | 0.001293 | 0.001468 |
| consign.test | RUN | 0.507306 | 2.887001 | 2.425806 | 0.001405 | 0.001407 | 0.001361 |
| consign_select.test | RUN | 0.516700 | 2.951948 | 2.353268 | 0.001275 | 0.001259 | 0.001226 |
| coroutine.test | LINK | 0.110295 | 0.276731 | 0.339831 | — | — | — |
| coroutine_select.test | LINK | 0.112570 | 0.270645 | 0.329627 | — | — | — |
| deadline_timer.test | RUN | 0.744372 | 3.813091 | 3.452554 | 0.002871 | 0.002915 | 0.002878 |
| deadline_timer_select.test | RUN | 0.750870 | 3.786324 | 3.443742 | 0.002378 | 0.002208 | 0.002346 |
| deferred.test | RUN | 0.117163 | 0.252828 | 0.311277 | 0.001310 | 0.001217 | 0.001364 |
| deferred_select.test | RUN | 0.117895 | 0.260527 | 0.313619 | 0.001238 | 0.001327 | 0.001249 |
| detached.test | LINK | 0.131095 | 0.285216 | 0.349231 | — | — | — |
| detached_select.test | LINK | 0.132502 | 0.286686 | 0.348308 | — | — | — |
| disposition.test | RUN | 0.128330 | 0.696754 | 0.654519 | 0.000922 | 0.001221 | 0.001418 |
| disposition_select.test | RUN | 0.128136 | 0.686215 | 0.657720 | 0.000939 | 0.001322 | 0.001531 |
| error.test | RUN | 0.116241 | 0.670485 | 0.579522 | 0.000930 | 0.001325 | 0.001272 |
| error_select.test | RUN | 0.117485 | 0.660962 | 0.580860 | 0.000947 | 0.001358 | 0.001223 |
| file_base.test | LINK | 0.145764 | 0.547819 | 0.638227 | — | — | — |
| file_base_select.test | LINK | 0.145025 | 0.544910 | 0.600124 | — | — | — |
| fwd_first.test | LINK | 0.334349 | 0.932744 | 1.176701 | — | — | — |
| fwd_last.test | LINK | 0.334882 | 0.795496 | 1.165205 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.121977 | 0.312415 | 0.411453 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.124912 | 0.312561 | 0.412159 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.543973 | 2.955518 | 2.425976 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.539745 | 3.032669 | 2.446188 | — | — | — |
| generic_raw_protocol.test | LINK | 0.545035 | 2.978483 | 2.423942 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.542769 | 3.038646 | 2.411916 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.473740 | 2.510939 | 2.058346 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.467401 | 2.514082 | 2.050270 | — | — | — |
| generic_stream_protocol.test | LINK | 0.504362 | 2.698330 | 2.226956 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.497729 | 2.733760 | 2.233162 | — | — | — |
| high_resolution_timer.test | LINK | 0.213288 | 0.478567 | 0.644585 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.214805 | 0.484174 | 0.662557 | — | — | — |
| immediate.test | LINK | 0.146513 | 0.364458 | 0.398748 | — | — | — |
| immediate_select.test | LINK | 0.145534 | 0.368235 | 0.397806 | — | — | — |
| inline_executor.test | RUN | 0.184552 | 0.574252 | 0.602171 | 0.000897 | 0.000926 | 0.000921 |
| inline_executor_select.test | RUN | 0.180887 | 0.571732 | 0.607126 | 0.000914 | 0.000920 | 0.000928 |
| inline_or_executor.test | RUN | 0.295578 | 1.737408 | 1.212591 | 0.000989 | 0.000936 | 0.000943 |
| inline_or_executor_select.test | RUN | 0.304940 | 1.767098 | 1.326115 | 0.000908 | 0.000958 | 0.000939 |
| io_context.test | RUN | 0.439157 | 2.665219 | 2.118226 | 0.001976 | 0.001798 | 0.002001 |
| io_context_select.test | RUN | 0.444177 | 2.586911 | 2.129967 | 0.001565 | 0.001759 | 0.002012 |
| io_context_strand.test | RUN | 0.415416 | 2.246482 | 1.834921 | 0.001894 | 0.001698 | 0.001792 |
| io_context_strand_select.test | RUN | 0.416081 | 2.199596 | 1.837074 | 0.001532 | 0.001576 | 0.001630 |
| ip_address.test | LINK | 0.149802 | 0.510211 | 0.554254 | — | — | — |
| ip_address_select.test | LINK | 0.149001 | 0.502614 | 0.533296 | — | — | — |
| ip_address_v4.test | LINK | 0.152353 | 0.537867 | 0.862328 | — | — | — |
| ip_address_v4_select.test | LINK | 0.153548 | 0.541997 | 0.877417 | — | — | — |
| ip_address_v6.test | LINK | 0.176385 | 0.709708 | 1.111723 | — | — | — |
| ip_address_v6_select.test | LINK | 0.174795 | 0.700681 | 1.102528 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.130557 | 0.334785 | 0.716944 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.128429 | 0.333107 | 0.697231 | — | — | — |
| ip_basic_resolver.test | LINK | 0.212483 | 0.615918 | 1.062586 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.220663 | 0.533966 | 1.080372 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.070639 | 0.243329 | 0.290521 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.070373 | 0.235489 | 0.290464 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.129988 | 0.497141 | 0.687656 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.129628 | 0.482899 | 0.688455 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.123925 | 0.471695 | 0.654661 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.122693 | 0.475356 | 0.652295 | — | — | — |
| ip_host_name.test | RUN | 0.133955 | 0.643277 | 0.751952 | 0.000908 | 0.001293 | 0.001190 |
| ip_host_name_select.test | RUN | 0.134490 | 0.639974 | 0.747013 | 0.000873 | 0.001313 | 0.001184 |
| ip_icmp.test | RUN | 0.684762 | 6.254514 | 4.950813 | 0.001010 | 0.001321 | 0.001242 |
| ip_icmp_select.test | RUN | 0.677354 | 6.433555 | 4.843506 | 0.000941 | 0.001375 | 0.001154 |
| ip_multicast.test | RUN | 0.382456 | 3.105778 | 2.780369 | 0.001066 | 0.001423 | 0.001643 |
| ip_multicast_select.test | RUN | 0.391164 | 3.064015 | 2.751631 | 0.001026 | 0.001291 | 0.001490 |
| ip_resolver_query_base.test | LINK | 0.084272 | 0.257413 | 0.308776 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.084675 | 0.256491 | 0.311658 | — | — | — |
| ip_tcp.test | RUN | 1.020611 | 9.331351 | 7.747480 | 0.001264 | 0.001870 | 0.001856 |
| ip_tcp_select.test | RUN | 1.023522 | 9.775528 | 7.576184 | 0.001220 | 0.002044 | 0.001631 |
| ip_udp.test | RUN | 0.728304 | 6.617021 | 5.304063 | 0.001148 | 0.001490 | 0.001590 |
| ip_udp_select.test | RUN | 0.724190 | 6.798577 | 5.144026 | 0.001004 | 0.001695 | 0.001654 |
| ip_unicast.test | RUN | 0.359055 | 2.877906 | 2.460910 | 0.001066 | 0.001368 | 0.001382 |
| ip_unicast_select.test | RUN | 0.359363 | 2.919736 | 2.462176 | 0.001040 | 0.001472 | 0.001338 |
| ip_v6_only.test | RUN | 0.365489 | 2.945383 | 2.584455 | 0.000969 | 0.001434 | 0.001287 |
| ip_v6_only_select.test | RUN | 0.376678 | 3.044086 | 2.515553 | 0.000990 | 0.001547 | 0.001244 |
| is_read_buffered.test | RUN | 0.250185 | 0.862534 | 1.312858 | 0.000871 | 0.001343 | 0.001280 |
| is_read_buffered_select.test | RUN | 0.254890 | 0.892111 | 1.363301 | 0.000907 | 0.001304 | 0.001144 |
| is_write_buffered.test | RUN | 0.254122 | 0.862579 | 1.282527 | 0.000893 | 0.001321 | 0.001208 |
| is_write_buffered_select.test | RUN | 0.255212 | 0.882493 | 1.312574 | 0.000896 | 0.001238 | 0.001283 |
| local_basic_endpoint.test | LINK | 0.125995 | 0.475690 | 0.659735 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.124922 | 0.477409 | 0.668274 | — | — | — |
| local_connect_pair.test | LINK | 0.343046 | 2.872255 | 2.331892 | — | — | — |
| local_connect_pair_select.test | LINK | 0.348978 | 2.866455 | 2.335134 | — | — | — |
| local_datagram_protocol.test | LINK | 0.452844 | 3.780869 | 3.342178 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.463318 | 3.849129 | 3.260649 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.464576 | 3.703758 | 3.312684 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.469142 | 3.781131 | 3.323564 | — | — | — |
| local_stream_protocol.test | LINK | 0.434802 | 3.517039 | 3.190278 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.441896 | 3.568390 | 3.110698 | — | — | — |
| placeholders.test | LINK | 0.076902 | 0.257333 | 0.340022 | — | — | — |
| placeholders_select.test | LINK | 0.078982 | 0.257324 | 0.331005 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.217022 | 0.722215 | 0.984584 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.224243 | 0.755564 | 1.178748 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.217905 | 0.726876 | 0.968817 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.228115 | 0.771726 | 1.155729 | — | — | — |
| posix_descriptor_base.test | LINK | 0.082177 | 0.264426 | 0.327781 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.082228 | 0.264334 | 0.316007 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.447640 | 3.590333 | 3.116420 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.463269 | 3.630996 | 3.175865 | — | — | — |
| prepend.test | RUN | 0.363824 | 2.930110 | 2.395834 | 0.001303 | 0.001487 | 0.001351 |
| prepend_select.test | RUN | 0.379262 | 3.002496 | 2.394288 | 0.001429 | 0.001491 | 0.001368 |
| random_access_file.test | LINK | 0.300744 | 0.661614 | 0.786452 | — | — | — |
| random_access_file_select.test | LINK | 0.309212 | 0.703655 | 0.997503 | — | — | — |
| read.test | RUN | 1.664020 | 18.057120 | 14.193980 | 0.001691 | 0.001654 | 0.002002 |
| read_select.test | RUN | 1.676458 | 17.969474 | 14.426585 | 0.001649 | 0.001854 | 0.001818 |
| read_at.test | RUN | 1.655827 | 23.977004 | 18.978669 | 0.001792 | 0.002385 | 0.002083 |
| read_at_select.test | RUN | 1.650687 | 23.954453 | 19.393553 | 0.001945 | 0.002302 | 0.002122 |
| read_until.test | RUN | 0.849057 | 7.137011 | 5.212308 | 0.001473 | 0.001506 | 0.001419 |
| read_until_select.test | RUN | 0.867109 | 7.161565 | 5.442467 | 0.001423 | 0.001462 | 0.001497 |
| readable_pipe.test | LINK | 0.530463 | 2.964894 | 2.411678 | — | — | — |
| readable_pipe_select.test | LINK | 0.543452 | 3.122265 | 2.560262 | — | — | — |
| recycling_allocator.test | RUN | 0.154560 | 0.412580 | 0.479158 | 0.001125 | 0.001179 | 0.001334 |
| recycling_allocator_select.test | RUN | 0.153842 | 0.415314 | 0.474344 | 0.001205 | 0.001188 | 0.001109 |
| redirect_disposition.test | LINK | 0.681684 | 4.071091 | 3.647579 | — | — | — |
| redirect_disposition_select.test | LINK | 0.693678 | 4.074847 | 3.619653 | — | — | — |
| redirect_error.test | LINK | 0.614534 | 3.440819 | 3.198597 | — | — | — |
| redirect_error_select.test | LINK | 0.618385 | 3.424927 | 3.193072 | — | — | — |
| registered_buffer.test | LINK | 0.147202 | 0.327896 | 0.429802 | — | — | — |
| registered_buffer_select.test | LINK | 0.151990 | 0.338400 | 0.421763 | — | — | — |
| signal_set.test | RUN | 0.510888 | 2.842744 | 2.271996 | 0.001295 | 0.001330 | 0.001407 |
| signal_set_select.test | RUN | 0.530129 | 2.973132 | 2.484522 | 0.001250 | 0.001284 | 0.001300 |
| signal_set_base.test | LINK | 0.120672 | 0.265853 | 0.300053 | — | — | — |
| signal_set_base_select.test | LINK | 0.117808 | 0.253383 | 0.304924 | — | — | — |
| socket_base.test | RUN | 0.613664 | 4.219517 | 3.373853 | 0.001513 | 0.001339 | 0.001361 |
| socket_base_select.test | RUN | 0.621866 | 4.086270 | 3.379275 | 0.001240 | 0.001471 | 0.001418 |
| spawn.test | RUN | 1.085286 | 6.939830 | 5.909410 | 0.001576 | 0.001585 | 0.001727 |
| spawn_select.test | RUN | 1.104632 | 6.867683 | 5.902667 | 0.001386 | 0.001656 | 0.001681 |
| static_thread_pool.test | RUN | 0.278887 | 0.634756 | 0.758941 | 0.001149 | 0.001251 | 0.001192 |
| static_thread_pool_select.test | RUN | 0.287885 | 0.690929 | 0.975837 | 0.001129 | 0.001134 | 0.001372 |
| steady_timer.test | LINK | 0.309051 | 0.715451 | 1.040723 | — | — | — |
| steady_timer_select.test | LINK | 0.315391 | 0.733915 | 1.067831 | — | — | — |
| strand.test | RUN | 0.678054 | 3.896978 | 3.511399 | 0.001883 | 0.001754 | 0.002142 |
| strand_select.test | RUN | 0.672047 | 3.876363 | 3.443267 | 0.001628 | 0.001669 | 0.001615 |
| stream_file.test | LINK | 0.295914 | 0.644622 | 0.790800 | — | — | — |
| stream_file_select.test | LINK | 0.304276 | 0.698866 | 1.000604 | — | — | — |
| streambuf.test | RUN | 0.178759 | 0.452873 | 0.560365 | 0.000846 | 0.000851 | 0.001270 |
| streambuf_select.test | RUN | 0.159728 | 0.364718 | 0.463511 | 0.000841 | 0.000892 | 0.000949 |
| system_timer.test | LINK | 0.436320 | 2.484106 | 2.120386 | — | — | — |
| system_timer_select.test | LINK | 0.439685 | 2.465812 | 2.027898 | — | — | — |
| system_context.test | LINK | 0.188625 | 0.416193 | 0.476907 | — | — | — |
| system_context_select.test | LINK | 0.196965 | 0.455306 | 0.592139 | — | — | — |
| system_executor.test | LINK | 0.255998 | 1.412940 | 0.961796 | — | — | — |
| system_executor_select.test | LINK | 0.263825 | 1.377938 | 1.049801 | — | — | — |
| this_coro.test | LINK | 0.070234 | 0.154201 | 0.184775 | — | — | — |
| this_coro_select.test | LINK | 0.070205 | 0.156869 | 0.183812 | — | — | — |
| thread_pool.test | RUN | 0.304667 | 1.823370 | 1.236362 | 0.001570 | 0.001808 | 0.001618 |
| thread_pool_select.test | RUN | 0.312112 | 1.834737 | 1.345208 | 0.001466 | 0.001694 | 0.001618 |
| time_traits.test | LINK | 0.161572 | 0.329801 | 0.377174 | — | — | — |
| time_traits_select.test | LINK | 0.159906 | 0.332021 | 0.380685 | — | — | — |
| ts_buffer.test | LINK | 0.153654 | 0.462639 | 0.401089 | — | — | — |
| ts_buffer_select.test | LINK | 0.154139 | 0.562044 | 0.402650 | — | — | — |
| ts_executor.test | LINK | 0.220600 | 0.759545 | 0.629298 | — | — | — |
| ts_executor_select.test | LINK | 0.227418 | 0.810426 | 0.782585 | — | — | — |
| ts_internet.test | LINK | 0.239967 | 0.852315 | 1.108323 | — | — | — |
| ts_internet_select.test | LINK | 0.243684 | 0.868091 | 1.300007 | — | — | — |
| ts_io_context.test | LINK | 0.191690 | 0.640769 | 0.719864 | — | — | — |
| ts_io_context_select.test | LINK | 0.205359 | 0.694026 | 0.976693 | — | — | — |
| ts_net.test | LINK | 0.284241 | 1.018399 | 1.555596 | — | — | — |
| ts_net_select.test | LINK | 0.289278 | 1.047520 | 1.593698 | — | — | — |
| ts_netfwd.test | LINK | 0.293521 | 0.999871 | 1.565475 | — | — | — |
| ts_netfwd_select.test | LINK | 0.298651 | 1.058278 | 1.583948 | — | — | — |
| ts_socket.test | LINK | 0.240147 | 0.807394 | 1.201476 | — | — | — |
| ts_socket_select.test | LINK | 0.241414 | 0.809157 | 1.230727 | — | — | — |
| ts_timer.test | LINK | 0.209763 | 0.707754 | 1.032506 | — | — | — |
| ts_timer_select.test | LINK | 0.214846 | 0.740688 | 1.049205 | — | — | — |
| use_awaitable.test | LINK | 0.070854 | 0.237201 | 0.286465 | — | — | — |
| use_awaitable_select.test | LINK | 0.070731 | 0.237913 | 0.290967 | — | — | — |
| wait_traits.test | LINK | 0.072747 | 0.236717 | 0.292478 | — | — | — |
| wait_traits_select.test | LINK | 0.070355 | 0.240711 | 0.291282 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.070933 | 0.236582 | 0.284664 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.069144 | 0.236822 | 0.297443 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.069494 | 0.235184 | 0.287488 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.070406 | 0.236170 | 0.289359 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.073685 | 0.235732 | 0.291502 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.069596 | 0.240350 | 0.293837 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.067416 | 0.235969 | 0.289623 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.066700 | 0.237763 | 0.295807 | — | — | — |
| windows_object_handle.test | LINK | 0.196945 | 0.656437 | 0.779411 | — | — | — |
| windows_object_handle_select.test | LINK | 0.205382 | 0.696474 | 0.982288 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.207855 | 0.682956 | 0.859630 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.212549 | 0.736525 | 1.028761 | — | — | — |
| windows_random_access_handle.test | LINK | 0.196689 | 0.655988 | 0.774768 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.200324 | 0.685756 | 0.986555 | — | — | — |
| windows_stream_handle.test | LINK | 0.193090 | 0.670299 | 0.772372 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.205401 | 0.703196 | 0.976880 | — | — | — |
| writable_pipe.test | LINK | 0.367717 | 2.929208 | 2.533187 | — | — | — |
| writable_pipe_select.test | LINK | 0.378407 | 3.078309 | 2.608203 | — | — | — |
| write.test | RUN | 1.535673 | 15.201483 | 13.912214 | 0.001872 | 0.001945 | 0.001947 |
| write_select.test | RUN | 1.598811 | 15.367948 | 13.925935 | 0.001702 | 0.001761 | 0.001986 |
| write_at.test | RUN | 1.688153 | 20.473744 | 17.905510 | 0.002038 | 0.002058 | 0.002104 |
| write_at_select.test | RUN | 1.686018 | 20.569491 | 17.873015 | 0.001876 | 0.002002 | 0.002098 |
| any_executor.test | RUN | 0.659041 | 6.570404 | 5.819825 | 0.001796 | 0.002083 | 0.001970 |
| blocking.test | RUN | 1.475648 | 9.009551 | 11.509462 | 0.003372 | 0.003381 | 0.003371 |
| blocking_adaptation.test | RUN | 0.755456 | 3.800094 | 5.266212 | 0.002238 | 0.002242 | 0.002122 |
| context_as.test | RUN | 0.421683 | 2.610570 | 1.794359 | 0.001277 | 0.001409 | 0.001568 |
| executor.test | RUN | 0.109286 | 0.247179 | 0.322572 | 0.001196 | 0.001148 | 0.001441 |
| inline_exception_handling.test | RUN | 1.463975 | 8.135391 | 11.276335 | 0.003477 | 0.002322 | 0.002284 |
| invocable_archetype.test | RUN | 0.108288 | 0.248312 | 0.295885 | 0.001190 | 0.001280 | 0.001295 |
| mapping.test | RUN | 1.481468 | 8.324417 | 11.258322 | 0.002431 | 0.002328 | 0.002393 |
| outstanding_work.test | RUN | 0.678625 | 3.643125 | 4.902957 | 0.002014 | 0.002062 | 0.002007 |
| prefer_only.test | RUN | 0.218472 | 1.435603 | 1.088675 | 0.001317 | 0.001273 | 0.001261 |
| relationship.test | RUN | 0.442332 | 3.119764 | 4.985130 | 0.001542 | 0.001548 | 0.002116 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.013× | 0.993×, 1.033× | 1.001× |
| clang | 0.994× | 0.997×, 0.992× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001203s | 0.001246s | 0.001200s | byte equality observed |
| any_completion_executor_select.test | 2 | 0.001160s | 0.001256s | 0.001184s | byte equality observed |
| any_completion_handler.test | 10 | 0.000997s | 0.000986s | 0.000997s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001003s | 0.001008s | 0.001012s | byte equality observed |
| any_io_executor.test | 8 | 0.001160s | 0.001145s | 0.001202s | byte equality observed |
| any_io_executor_select.test | 8 | 0.001166s | 0.001169s | 0.001198s | byte equality observed |
| append.test | 10 | 0.000955s | 0.000949s | 0.000955s | byte equality observed |
| append_select.test | 10 | 0.000959s | 0.000946s | 0.000942s | byte equality observed |
| as_tuple.test | 10 | 0.001021s | 0.001006s | 0.001022s | byte equality observed |
| as_tuple_select.test | 10 | 0.000941s | 0.000960s | 0.000957s | byte equality observed |
| bind_allocator.test | 1 | 0.001445s | 0.001469s | 0.001467s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001087s | 0.001090s | 0.001209s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000878s | 0.000882s | 0.000897s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000792s | 0.000806s | 0.000797s | byte equality observed |
| bind_executor.test | 1 | 0.001461s | 0.001455s | 0.001438s | byte equality observed |
| bind_executor_select.test | 1 | 0.001677s | 0.001671s | 0.001786s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000905s | 0.000905s | 0.000884s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000879s | 0.000859s | 0.000875s | byte equality observed |
| buffer.test | 10 | 0.000841s | 0.000812s | 0.000840s | byte equality observed |
| buffer_select.test | 10 | 0.000804s | 0.000810s | 0.000829s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001037s | 0.001017s | 0.001000s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001013s | 0.001007s | 0.000989s | byte equality observed |
| buffered_stream.test | 10 | 0.001026s | 0.001003s | 0.000995s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000989s | 0.001000s | 0.000974s | byte equality observed |
| buffered_write_stream.test | 10 | 0.000996s | 0.001002s | 0.001005s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001015s | 0.001011s | 0.000992s | byte equality observed |
| buffers_iterator.test | 10 | 0.000792s | 0.000780s | 0.000812s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000774s | 0.000751s | 0.000765s | byte equality observed |
| cancel_after.test | 1 | 0.003235s | 0.003096s | 0.003344s | byte equality observed |
| cancel_after_select.test | 1 | 0.002719s | 0.002648s | 0.002847s | byte equality observed |
| cancel_at.test | 1 | 0.003302s | 0.003331s | 0.003464s | byte equality observed |
| cancel_at_select.test | 1 | 0.003367s | 0.003292s | 0.003329s | byte equality observed |
| co_composed.test | 10 | 0.000843s | 0.000854s | 0.000810s | byte equality observed |
| co_composed_select.test | 10 | 0.000795s | 0.000785s | 0.000782s | byte equality observed |
| compose.test | 1 | 0.001561s | 0.001495s | 0.001560s | byte equality observed |
| compose_select.test | 1 | 0.001210s | 0.001245s | 0.001210s | byte equality observed |
| composed.test | 1 | 0.001801s | 0.001740s | 0.001840s | byte equality observed |
| composed_select.test | 1 | 0.001333s | 0.001427s | 0.001494s | byte equality observed |
| config.test | 10 | 0.000904s | 0.000926s | 0.000898s | byte equality observed |
| config_select.test | 10 | 0.000857s | 0.000880s | 0.000867s | byte equality observed |
| connect_pipe.test | 10 | 0.000882s | 0.000865s | 0.000885s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000881s | 0.000879s | 0.000898s | byte equality observed |
| consign.test | 10 | 0.000867s | 0.000842s | 0.000847s | byte equality observed |
| consign_select.test | 10 | 0.000832s | 0.000827s | 0.000801s | byte equality observed |
| deadline_timer.test | 1 | 0.002265s | 0.002217s | 0.002249s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001876s | 0.001904s | 0.001967s | byte equality observed |
| deferred.test | 10 | 0.000807s | 0.000826s | 0.000816s | byte equality observed |
| deferred_select.test | 10 | 0.000731s | 0.000743s | 0.000739s | byte equality observed |
| disposition.test | 10 | 0.000771s | 0.000786s | 0.000770s | byte equality observed |
| disposition_select.test | 10 | 0.000766s | 0.000766s | 0.000772s | byte equality observed |
| error.test | 10 | 0.000748s | 0.000763s | 0.000747s | byte equality observed |
| error_select.test | 10 | 0.000742s | 0.000761s | 0.000746s | byte equality observed |
| inline_executor.test | 10 | 0.000742s | 0.000746s | 0.000762s | byte equality observed |
| inline_executor_select.test | 10 | 0.000754s | 0.000765s | 0.000766s | byte equality observed |
| inline_or_executor.test | 10 | 0.000752s | 0.000769s | 0.000762s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000768s | 0.000762s | 0.000770s | byte equality observed |
| io_context.test | 1 | 0.001778s | 0.001781s | 0.001792s | byte equality observed |
| io_context_select.test | 1 | 0.002102s | 0.002048s | 0.002098s | byte equality observed |
| io_context_strand.test | 1 | 0.002080s | 0.002067s | 0.002177s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001798s | 0.001822s | 0.001773s | byte equality observed |
| ip_host_name.test | 10 | 0.000832s | 0.000845s | 0.000825s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000760s | 0.000758s | 0.000737s | byte equality observed |
| ip_icmp.test | 10 | 0.000768s | 0.000780s | 0.000758s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000762s | 0.000776s | 0.000759s | byte equality observed |
| ip_multicast.test | 10 | 0.000843s | 0.000839s | 0.000832s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000821s | 0.000819s | 0.000792s | byte equality observed |
| ip_tcp.test | 10 | 0.001044s | 0.001030s | 0.001048s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001010s | 0.000990s | 0.000999s | byte equality observed |
| ip_udp.test | 10 | 0.000856s | 0.000838s | 0.000837s | byte equality observed |
| ip_udp_select.test | 10 | 0.000847s | 0.000837s | 0.000839s | byte equality observed |
| ip_unicast.test | 10 | 0.000815s | 0.000799s | 0.000796s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000805s | 0.000795s | 0.000791s | byte equality observed |
| ip_v6_only.test | 10 | 0.000812s | 0.000803s | 0.000791s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000804s | 0.000787s | 0.000784s | byte equality observed |
| is_read_buffered.test | 10 | 0.000754s | 0.000734s | 0.000727s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000741s | 0.000739s | 0.000731s | byte equality observed |
| is_write_buffered.test | 10 | 0.000747s | 0.000736s | 0.000729s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000742s | 0.000735s | 0.000726s | byte equality observed |
| prepend.test | 10 | 0.000800s | 0.000820s | 0.000779s | byte equality observed |
| prepend_select.test | 10 | 0.000779s | 0.000839s | 0.000767s | byte equality observed |
| read.test | 10 | 0.001095s | 0.001124s | 0.001058s | byte equality observed |
| read_at.test | 10 | 0.001308s | 0.001442s | 0.001294s | byte equality observed |
| read_at_select.test | 10 | 0.001315s | 0.001462s | 0.001293s | byte equality observed |
| read_select.test | 10 | 0.001088s | 0.001137s | 0.001053s | byte equality observed |
| read_until.test | 10 | 0.000905s | 0.000939s | 0.000865s | byte equality observed |
| read_until_select.test | 10 | 0.000900s | 0.000945s | 0.000876s | byte equality observed |
| recycling_allocator.test | 10 | 0.000800s | 0.000795s | 0.000730s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000816s | 0.000779s | 0.000741s | byte equality observed |
| signal_set.test | 10 | 0.000838s | 0.000834s | 0.000781s | byte equality observed |
| signal_set_select.test | 10 | 0.000829s | 0.000861s | 0.000807s | byte equality observed |
| socket_base.test | 10 | 0.000894s | 0.000903s | 0.000887s | byte equality observed |
| socket_base_select.test | 10 | 0.000896s | 0.000935s | 0.000864s | byte equality observed |
| spawn.test | 10 | 0.000961s | 0.000948s | 0.000945s | byte equality observed |
| spawn_select.test | 10 | 0.000973s | 0.000977s | 0.000958s | byte equality observed |
| static_thread_pool.test | 10 | 0.000812s | 0.000807s | 0.000779s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000768s | 0.000748s | 0.000758s | byte equality observed |
| strand.test | 1 | 0.001698s | 0.001681s | 0.001729s | byte equality observed |
| strand_select.test | 1 | 0.001399s | 0.001412s | 0.001459s | byte equality observed |
| streambuf.test | 10 | 0.000869s | 0.000891s | 0.000859s | byte equality observed |
| streambuf_select.test | 10 | 0.000824s | 0.000842s | 0.000818s | byte equality observed |
| thread_pool.test | 10 | 0.001546s | 0.001550s | 0.001515s | byte equality observed |
| thread_pool_select.test | 10 | 0.001520s | 0.001513s | 0.001485s | byte equality observed |
| write.test | 10 | 0.001207s | 0.001182s | 0.001167s | byte equality observed |
| write_at.test | 10 | 0.001295s | 0.001322s | 0.001268s | byte equality observed |
| write_at_select.test | 10 | 0.001285s | 0.001280s | 0.001302s | byte equality observed |
| write_select.test | 10 | 0.001178s | 0.001169s | 0.001141s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
