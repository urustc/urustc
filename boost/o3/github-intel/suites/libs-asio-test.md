# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.526471 | 3.390931 | 2.925945 | 0.001697 | 0.001897 | 0.001913 |
| any_completion_executor_select.test | RUN | 0.537754 | 3.384958 | 3.120763 | 0.001772 | 0.001704 | 0.001564 |
| any_completion_handler.test | RUN | 0.584227 | 3.089884 | 2.750023 | 0.001357 | 0.001263 | 0.001428 |
| any_completion_handler_select.test | RUN | 0.602495 | 3.171351 | 2.893933 | 0.001642 | 0.001474 | 0.001316 |
| any_io_executor.test | RUN | 0.559223 | 3.585179 | 3.245446 | 0.001798 | 0.001527 | 0.001476 |
| any_io_executor_select.test | RUN | 0.561305 | 3.553203 | 3.357591 | 0.001644 | 0.001710 | 0.001784 |
| append.test | RUN | 0.513147 | 2.912653 | 2.409465 | 0.001128 | 0.001287 | 0.001355 |
| append_select.test | RUN | 0.517591 | 2.970897 | 2.391860 | 0.001294 | 0.001323 | 0.001140 |
| as_tuple.test | RUN | 0.658948 | 3.500149 | 3.380789 | 0.001350 | 0.001400 | 0.001295 |
| as_tuple_select.test | RUN | 0.666565 | 3.427306 | 3.346987 | 0.001406 | 0.001421 | 0.001161 |
| associated_allocator.test | LINK | 0.130230 | 0.274918 | 0.356228 | — | — | — |
| associated_allocator_select.test | LINK | 0.131318 | 0.275807 | 0.349750 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.144846 | 0.297640 | 0.389559 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.141522 | 0.297998 | 0.389328 | — | — | — |
| associated_executor.test | LINK | 0.210364 | 0.532116 | 0.672695 | — | — | — |
| associated_executor_select.test | LINK | 0.210420 | 0.531489 | 0.662128 | — | — | — |
| associated_immediate_executor.test | LINK | 0.189784 | 0.493448 | 0.579273 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.191154 | 0.495862 | 0.584884 | — | — | — |
| associator.test | LINK | 0.100264 | 0.230789 | 0.291747 | — | — | — |
| associator_select.test | LINK | 0.105545 | 0.231713 | 0.294783 | — | — | — |
| awaitable.test | LINK | 0.105630 | 0.238559 | 0.293804 | — | — | — |
| awaitable_select.test | LINK | 0.107974 | 0.235719 | 0.288107 | — | — | — |
| basic_datagram_socket.test | LINK | 0.333382 | 0.754565 | 1.092218 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.333736 | 0.780185 | 1.122972 | — | — | — |
| basic_deadline_timer.test | LINK | 0.392825 | 0.863925 | 1.248114 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.398968 | 0.906256 | 1.289895 | — | — | — |
| basic_file.test | LINK | 0.104903 | 0.235334 | 0.288519 | — | — | — |
| basic_file_select.test | LINK | 0.105891 | 0.235134 | 0.295935 | — | — | — |
| basic_random_access_file.test | LINK | 0.110330 | 0.231364 | 0.298165 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.106217 | 0.229095 | 0.293758 | — | — | — |
| basic_raw_socket.test | LINK | 0.334577 | 0.745131 | 1.114225 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.336924 | 0.765077 | 1.131560 | — | — | — |
| basic_readable_pipe.test | LINK | 0.319352 | 0.709945 | 0.958647 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.337115 | 0.759981 | 1.157003 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.334511 | 0.751654 | 1.114891 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.338551 | 0.762734 | 1.137926 | — | — | — |
| basic_signal_set.test | LINK | 0.304072 | 0.695071 | 0.866036 | — | — | — |
| basic_signal_set_select.test | LINK | 0.319323 | 0.724492 | 1.076043 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.336111 | 0.747227 | 1.115292 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.344955 | 0.760308 | 1.146423 | — | — | — |
| basic_stream_file.test | LINK | 0.104453 | 0.239306 | 0.295208 | — | — | — |
| basic_stream_file_select.test | LINK | 0.106774 | 0.240042 | 0.295154 | — | — | — |
| basic_stream_socket.test | LINK | 0.329561 | 0.751444 | 1.107697 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.330909 | 0.759802 | 1.128356 | — | — | — |
| basic_streambuf.test | LINK | 0.160663 | 0.342898 | 0.426012 | — | — | — |
| basic_streambuf_select.test | LINK | 0.162391 | 0.342727 | 0.433469 | — | — | — |
| basic_waitable_timer.test | LINK | 0.310547 | 0.711717 | 1.038704 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.313434 | 0.720184 | 1.066513 | — | — | — |
| basic_writable_pipe.test | LINK | 0.317520 | 0.714821 | 0.973990 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.333881 | 0.756198 | 1.165018 | — | — | — |
| bind_allocator.test | RUN | 0.550181 | 2.898282 | 2.622553 | 0.001682 | 0.001308 | 0.001636 |
| bind_allocator_select.test | RUN | 0.560221 | 2.964288 | 2.618248 | 0.001542 | 0.001405 | 0.001535 |
| bind_cancellation_slot.test | RUN | 0.560779 | 2.973541 | 2.676475 | 0.000951 | 0.000964 | 0.000897 |
| bind_cancellation_slot_select.test | RUN | 0.567413 | 2.949910 | 2.588727 | 0.000958 | 0.000896 | 0.000892 |
| bind_executor.test | RUN | 0.379129 | 2.012334 | 1.642588 | 0.001529 | 0.001516 | 0.001566 |
| bind_executor_select.test | RUN | 0.380846 | 2.022062 | 1.622045 | 0.001254 | 0.001225 | 0.001383 |
| bind_immediate_executor.test | RUN | 0.282992 | 1.649714 | 1.049933 | 0.000928 | 0.000914 | 0.000883 |
| bind_immediate_executor_select.test | RUN | 0.288268 | 1.616331 | 1.153070 | 0.000882 | 0.000900 | 0.000910 |
| buffer.test | RUN | 0.166651 | 0.680020 | 0.622443 | 0.000860 | 0.000926 | 0.000867 |
| buffer_select.test | RUN | 0.167609 | 0.683357 | 0.618018 | 0.000881 | 0.000887 | 0.000836 |
| buffer_registration.test | LINK | 0.126756 | 0.335233 | 0.357388 | — | — | — |
| buffer_registration_select.test | LINK | 0.127264 | 0.334754 | 0.357005 | — | — | — |
| buffered_read_stream.test | RUN | 0.631700 | 4.471158 | 3.766615 | 0.001198 | 0.001526 | 0.001584 |
| buffered_read_stream_select.test | RUN | 0.642732 | 4.532707 | 3.688486 | 0.001128 | 0.001399 | 0.001435 |
| buffered_stream.test | RUN | 0.838650 | 7.118467 | 6.701434 | 0.001742 | 0.001493 | 0.001586 |
| buffered_stream_select.test | RUN | 0.863934 | 7.166231 | 6.517710 | 0.001523 | 0.001568 | 0.001445 |
| buffered_write_stream.test | RUN | 1.084150 | 6.158564 | 5.804768 | 0.001772 | 0.001659 | 0.001551 |
| buffered_write_stream_select.test | RUN | 1.094570 | 6.173490 | 5.554206 | 0.001386 | 0.001584 | 0.001592 |
| buffers_iterator.test | RUN | 0.296558 | 0.544678 | 0.885154 | 0.001353 | 0.001210 | 0.001143 |
| buffers_iterator_select.test | RUN | 0.295165 | 0.547829 | 0.885565 | 0.001103 | 0.001147 | 0.001083 |
| cancel_after.test | RUN | 0.884074 | 4.810643 | 4.063569 | 0.003009 | 0.002431 | 0.003274 |
| cancel_after_select.test | RUN | 0.904829 | 4.783485 | 4.068210 | 0.002557 | 0.002475 | 0.003372 |
| cancel_at.test | RUN | 0.746062 | 4.310219 | 3.987838 | 0.002730 | 0.002251 | 0.002866 |
| cancel_at_select.test | RUN | 0.738200 | 4.251195 | 3.951791 | 0.002532 | 0.002137 | 0.002876 |
| cancellation_signal.test | LINK | 0.094034 | 0.195024 | 0.244639 | — | — | — |
| cancellation_signal_select.test | LINK | 0.093486 | 0.196705 | 0.289160 | — | — | — |
| cancellation_state.test | LINK | 0.091806 | 0.197947 | 0.326610 | — | — | — |
| cancellation_state_select.test | LINK | 0.090078 | 0.196183 | 0.360988 | — | — | — |
| cancellation_type.test | LINK | 0.099750 | 0.154852 | 0.289558 | — | — | — |
| cancellation_type_select.test | LINK | 0.103607 | 0.154169 | 0.289203 | — | — | — |
| co_composed.test | RUN | 0.106238 | 0.154645 | 0.283862 | 0.001234 | 0.000911 | 0.001009 |
| co_composed_select.test | RUN | 0.105959 | 0.154785 | 0.284471 | 0.001106 | 0.001242 | 0.001005 |
| co_spawn.test | LINK | 0.106828 | 0.226109 | 0.283869 | — | — | — |
| co_spawn_select.test | LINK | 0.105254 | 0.233254 | 0.287038 | — | — | — |
| completion_condition.test | LINK | 0.138400 | 0.363586 | 0.383294 | — | — | — |
| completion_condition_select.test | LINK | 0.140972 | 0.347923 | 0.377170 | — | — | — |
| compose.test | RUN | 0.676598 | 3.684545 | 3.297449 | 0.001624 | 0.001572 | 0.001618 |
| compose_select.test | RUN | 0.683457 | 3.639703 | 3.232788 | 0.001369 | 0.001454 | 0.001179 |
| composed.test | RUN | 0.667603 | 3.635155 | 3.193076 | 0.001266 | 0.001230 | 0.001367 |
| composed_select.test | RUN | 0.680391 | 3.587659 | 3.170535 | 0.001181 | 0.001136 | 0.001221 |
| config.test | RUN | 0.347169 | 2.405511 | 1.433475 | 0.001419 | 0.001296 | 0.001149 |
| config_select.test | RUN | 0.391765 | 2.458383 | 1.616485 | 0.001248 | 0.001216 | 0.001175 |
| connect.test | LINK | 1.079331 | 7.794655 | 6.886974 | — | — | — |
| connect_select.test | LINK | 1.092739 | 7.845356 | 6.926969 | — | — | — |
| connect_pipe.test | RUN | 0.574617 | 2.947095 | 2.560095 | 0.001242 | 0.001438 | 0.001240 |
| connect_pipe_select.test | RUN | 0.596686 | 3.059251 | 2.741385 | 0.001256 | 0.001388 | 0.001295 |
| consign.test | RUN | 0.504724 | 2.883250 | 2.360195 | 0.001235 | 0.001192 | 0.001338 |
| consign_select.test | RUN | 0.512409 | 2.923902 | 2.321025 | 0.001270 | 0.001328 | 0.001029 |
| coroutine.test | LINK | 0.104748 | 0.274547 | 0.331061 | — | — | — |
| coroutine_select.test | LINK | 0.104081 | 0.275985 | 0.322421 | — | — | — |
| deadline_timer.test | RUN | 0.728850 | 3.804276 | 3.340839 | 0.002410 | 0.002599 | 0.002808 |
| deadline_timer_select.test | RUN | 0.733958 | 3.749993 | 3.309489 | 0.002362 | 0.002244 | 0.002272 |
| deferred.test | RUN | 0.117057 | 0.261796 | 0.308122 | 0.001259 | 0.001305 | 0.001249 |
| deferred_select.test | RUN | 0.112627 | 0.258723 | 0.314513 | 0.001158 | 0.001249 | 0.001206 |
| detached.test | LINK | 0.128363 | 0.285000 | 0.351002 | — | — | — |
| detached_select.test | LINK | 0.128061 | 0.286902 | 0.352160 | — | — | — |
| disposition.test | RUN | 0.120860 | 0.692777 | 0.654434 | 0.000888 | 0.001203 | 0.001274 |
| disposition_select.test | RUN | 0.120723 | 0.683505 | 0.653081 | 0.000867 | 0.001179 | 0.001295 |
| error.test | RUN | 0.112923 | 0.661883 | 0.577417 | 0.000879 | 0.001312 | 0.001315 |
| error_select.test | RUN | 0.109203 | 0.663780 | 0.584090 | 0.000849 | 0.001325 | 0.001131 |
| file_base.test | LINK | 0.139609 | 0.540700 | 0.628599 | — | — | — |
| file_base_select.test | LINK | 0.137334 | 0.542641 | 0.549367 | — | — | — |
| fwd_first.test | LINK | 0.325831 | 0.869877 | 1.130427 | — | — | — |
| fwd_last.test | LINK | 0.324485 | 0.777573 | 1.130005 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.119099 | 0.308194 | 0.409125 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.117874 | 0.311869 | 0.406941 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.533785 | 2.907070 | 2.404579 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.527299 | 3.012199 | 2.386762 | — | — | — |
| generic_raw_protocol.test | LINK | 0.533134 | 2.906923 | 2.373102 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.530070 | 3.003714 | 2.348767 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.463439 | 2.465632 | 2.039014 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.469838 | 2.488680 | 2.033768 | — | — | — |
| generic_stream_protocol.test | LINK | 0.491377 | 2.651597 | 2.183298 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.492504 | 2.712921 | 2.173670 | — | — | — |
| high_resolution_timer.test | LINK | 0.207189 | 0.456361 | 0.636248 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.208370 | 0.475218 | 0.651186 | — | — | — |
| immediate.test | LINK | 0.139112 | 0.354650 | 0.392170 | — | — | — |
| immediate_select.test | LINK | 0.139483 | 0.353220 | 0.392050 | — | — | — |
| inline_executor.test | RUN | 0.176925 | 0.563930 | 0.591058 | 0.000932 | 0.000921 | 0.000899 |
| inline_executor_select.test | RUN | 0.176206 | 0.560803 | 0.590125 | 0.000869 | 0.000877 | 0.000873 |
| inline_or_executor.test | RUN | 0.285124 | 1.712597 | 1.198164 | 0.000892 | 0.000942 | 0.000830 |
| inline_or_executor_select.test | RUN | 0.295898 | 1.755645 | 1.293914 | 0.000903 | 0.000967 | 0.000833 |
| io_context.test | RUN | 0.428761 | 2.621029 | 2.062278 | 0.001744 | 0.001522 | 0.001886 |
| io_context_select.test | RUN | 0.433040 | 2.574283 | 2.067147 | 0.001432 | 0.001425 | 0.001647 |
| io_context_strand.test | RUN | 0.405574 | 2.222782 | 1.793222 | 0.001702 | 0.001528 | 0.001635 |
| io_context_strand_select.test | RUN | 0.412713 | 2.165550 | 1.783593 | 0.001414 | 0.001397 | 0.001648 |
| ip_address.test | LINK | 0.145946 | 0.500418 | 0.735675 | — | — | — |
| ip_address_select.test | LINK | 0.145720 | 0.503456 | 0.655129 | — | — | — |
| ip_address_v4.test | LINK | 0.149874 | 0.524574 | 0.885615 | — | — | — |
| ip_address_v4_select.test | LINK | 0.144301 | 0.526227 | 0.910187 | — | — | — |
| ip_address_v6.test | LINK | 0.164752 | 0.687497 | 1.091000 | — | — | — |
| ip_address_v6_select.test | LINK | 0.166141 | 0.691513 | 1.095941 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.126454 | 0.332557 | 0.702120 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.124180 | 0.330304 | 0.710338 | — | — | — |
| ip_basic_resolver.test | LINK | 0.218567 | 0.712253 | 1.046564 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.221603 | 0.740118 | 1.058421 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.067712 | 0.153291 | 0.297005 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.066699 | 0.233337 | 0.297258 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.126980 | 0.484256 | 0.667679 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.126148 | 0.483978 | 0.669074 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.118694 | 0.459573 | 0.646728 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.117713 | 0.470821 | 0.650214 | — | — | — |
| ip_host_name.test | RUN | 0.127415 | 0.635863 | 0.732633 | 0.000834 | 0.001307 | 0.001179 |
| ip_host_name_select.test | RUN | 0.125997 | 0.640407 | 0.733688 | 0.000862 | 0.001361 | 0.001107 |
| ip_icmp.test | RUN | 0.665856 | 6.222573 | 4.987291 | 0.000939 | 0.001396 | 0.001126 |
| ip_icmp_select.test | RUN | 0.669219 | 6.329809 | 4.897558 | 0.000854 | 0.001285 | 0.001247 |
| ip_multicast.test | RUN | 0.373922 | 3.071938 | 2.780391 | 0.001018 | 0.001450 | 0.001358 |
| ip_multicast_select.test | RUN | 0.381366 | 3.068642 | 2.738623 | 0.000925 | 0.001343 | 0.001364 |
| ip_resolver_query_base.test | LINK | 0.080943 | 0.253284 | 0.311753 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.077869 | 0.255703 | 0.318157 | — | — | — |
| ip_tcp.test | RUN | 0.977764 | 9.156161 | 7.725075 | 0.001237 | 0.001812 | 0.001627 |
| ip_tcp_select.test | RUN | 0.984184 | 9.546950 | 7.524719 | 0.001206 | 0.001814 | 0.001633 |
| ip_udp.test | RUN | 0.710058 | 6.498763 | 5.334487 | 0.000968 | 0.001315 | 0.001284 |
| ip_udp_select.test | RUN | 0.703024 | 6.646358 | 5.164384 | 0.001061 | 0.001304 | 0.001389 |
| ip_unicast.test | RUN | 0.347949 | 2.817382 | 2.432923 | 0.000952 | 0.001449 | 0.001353 |
| ip_unicast_select.test | RUN | 0.348852 | 2.839359 | 2.406900 | 0.000979 | 0.001282 | 0.001222 |
| ip_v6_only.test | RUN | 0.358159 | 2.885124 | 2.542355 | 0.000957 | 0.001358 | 0.001356 |
| ip_v6_only_select.test | RUN | 0.369634 | 2.977015 | 2.518098 | 0.000910 | 0.001321 | 0.001166 |
| is_read_buffered.test | RUN | 0.246360 | 0.843657 | 1.299856 | 0.000877 | 0.001303 | 0.001141 |
| is_read_buffered_select.test | RUN | 0.250729 | 0.864744 | 1.333050 | 0.000927 | 0.001160 | 0.001177 |
| is_write_buffered.test | RUN | 0.241908 | 0.843263 | 1.267586 | 0.000865 | 0.001133 | 0.001068 |
| is_write_buffered_select.test | RUN | 0.247736 | 0.861584 | 1.293092 | 0.000903 | 0.001238 | 0.001132 |
| local_basic_endpoint.test | LINK | 0.116837 | 0.467200 | 0.661513 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.116499 | 0.466104 | 0.658011 | — | — | — |
| local_connect_pair.test | LINK | 0.325790 | 2.837510 | 2.310870 | — | — | — |
| local_connect_pair_select.test | LINK | 0.339063 | 2.832058 | 2.275920 | — | — | — |
| local_datagram_protocol.test | LINK | 0.452237 | 3.687843 | 3.267683 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.464819 | 3.714515 | 3.198379 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.464731 | 3.676219 | 3.286562 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.468028 | 3.702161 | 3.270235 | — | — | — |
| local_stream_protocol.test | LINK | 0.437640 | 3.486489 | 3.126842 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.437729 | 3.487403 | 3.096410 | — | — | — |
| placeholders.test | LINK | 0.078918 | 0.255194 | 0.323274 | — | — | — |
| placeholders_select.test | LINK | 0.074505 | 0.256653 | 0.321371 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.208721 | 0.711397 | 0.970520 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.217347 | 0.751110 | 1.156863 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.207320 | 0.720627 | 0.948743 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.215863 | 0.754277 | 1.161327 | — | — | — |
| posix_descriptor_base.test | LINK | 0.083537 | 0.262546 | 0.318863 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.080334 | 0.258686 | 0.320016 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.443752 | 3.566435 | 3.044417 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.455376 | 3.577455 | 3.123686 | — | — | — |
| prepend.test | RUN | 0.336120 | 2.863064 | 2.392637 | 0.000989 | 0.001258 | 0.001326 |
| prepend_select.test | RUN | 0.346279 | 2.932263 | 2.371241 | 0.000938 | 0.001149 | 0.001162 |
| random_access_file.test | LINK | 0.198820 | 0.637817 | 0.784382 | — | — | — |
| random_access_file_select.test | LINK | 0.207980 | 0.672583 | 0.983770 | — | — | — |
| read.test | RUN | 1.570377 | 18.075131 | 13.714556 | 0.001721 | 0.001847 | 0.001736 |
| read_select.test | RUN | 1.648860 | 17.925855 | 13.947308 | 0.001727 | 0.001822 | 0.001743 |
| read_at.test | RUN | 1.650417 | 23.476254 | 18.351312 | 0.002039 | 0.002256 | 0.001941 |
| read_at_select.test | RUN | 1.655984 | 23.132570 | 18.569192 | 0.002052 | 0.002099 | 0.001958 |
| read_until.test | RUN | 0.850892 | 7.015475 | 5.090870 | 0.001487 | 0.001498 | 0.001533 |
| read_until_select.test | RUN | 0.862676 | 7.094056 | 5.266613 | 0.001430 | 0.001245 | 0.001227 |
| readable_pipe.test | LINK | 0.537354 | 2.871921 | 2.360257 | — | — | — |
| readable_pipe_select.test | LINK | 0.549209 | 3.025079 | 2.512096 | — | — | — |
| recycling_allocator.test | RUN | 0.151960 | 0.398479 | 0.460440 | 0.001078 | 0.001187 | 0.001157 |
| recycling_allocator_select.test | RUN | 0.155696 | 0.405794 | 0.467455 | 0.001141 | 0.001264 | 0.001096 |
| redirect_disposition.test | LINK | 0.698086 | 4.063027 | 3.608925 | — | — | — |
| redirect_disposition_select.test | LINK | 0.709002 | 4.044986 | 3.598563 | — | — | — |
| redirect_error.test | LINK | 0.628959 | 3.350626 | 3.107420 | — | — | — |
| redirect_error_select.test | LINK | 0.631940 | 3.303757 | 3.100139 | — | — | — |
| registered_buffer.test | LINK | 0.149402 | 0.330478 | 0.412776 | — | — | — |
| registered_buffer_select.test | LINK | 0.150809 | 0.322146 | 0.414004 | — | — | — |
| signal_set.test | RUN | 0.522318 | 2.857943 | 2.230656 | 0.001257 | 0.001255 | 0.001133 |
| signal_set_select.test | RUN | 0.533919 | 2.947697 | 2.460544 | 0.001276 | 0.001193 | 0.001203 |
| signal_set_base.test | LINK | 0.122638 | 0.255518 | 0.313152 | — | — | — |
| signal_set_base_select.test | LINK | 0.122518 | 0.259954 | 0.308092 | — | — | — |
| socket_base.test | RUN | 0.629950 | 4.136422 | 3.440073 | 0.001372 | 0.001412 | 0.001340 |
| socket_base_select.test | RUN | 0.635216 | 4.056281 | 3.394387 | 0.001249 | 0.001342 | 0.001353 |
| spawn.test | RUN | 1.087213 | 6.884138 | 5.963398 | 0.001447 | 0.001519 | 0.001437 |
| spawn_select.test | RUN | 1.089567 | 6.844276 | 5.930153 | 0.001454 | 0.001544 | 0.001362 |
| static_thread_pool.test | RUN | 0.277025 | 0.646673 | 0.769190 | 0.001188 | 0.001257 | 0.001119 |
| static_thread_pool_select.test | RUN | 0.290750 | 0.678999 | 0.964109 | 0.001104 | 0.001138 | 0.001133 |
| steady_timer.test | LINK | 0.310257 | 0.690179 | 1.096464 | — | — | — |
| steady_timer_select.test | LINK | 0.319090 | 0.712380 | 1.117911 | — | — | — |
| strand.test | RUN | 0.677470 | 3.849172 | 3.538305 | 0.001931 | 0.001833 | 0.001948 |
| strand_select.test | RUN | 0.678706 | 3.830731 | 3.471555 | 0.002019 | 0.001847 | 0.001557 |
| stream_file.test | LINK | 0.294903 | 0.575029 | 0.811790 | — | — | — |
| stream_file_select.test | LINK | 0.300128 | 0.538594 | 0.997318 | — | — | — |
| streambuf.test | RUN | 0.162854 | 0.359762 | 0.556370 | 0.000798 | 0.000880 | 0.001103 |
| streambuf_select.test | RUN | 0.166226 | 0.356575 | 0.456009 | 0.000860 | 0.000881 | 0.000869 |
| system_timer.test | LINK | 0.435034 | 2.459529 | 2.120044 | — | — | — |
| system_timer_select.test | LINK | 0.438760 | 2.402151 | 1.986333 | — | — | — |
| system_context.test | LINK | 0.190173 | 0.416348 | 0.476890 | — | — | — |
| system_context_select.test | LINK | 0.197303 | 0.438234 | 0.591533 | — | — | — |
| system_executor.test | LINK | 0.256336 | 1.398379 | 0.952073 | — | — | — |
| system_executor_select.test | LINK | 0.265118 | 1.358067 | 1.052688 | — | — | — |
| this_coro.test | LINK | 0.069106 | 0.154543 | 0.182402 | — | — | — |
| this_coro_select.test | LINK | 0.069761 | 0.153893 | 0.183715 | — | — | — |
| thread_pool.test | RUN | 0.300727 | 1.799798 | 1.245086 | 0.001539 | 0.001573 | 0.001592 |
| thread_pool_select.test | RUN | 0.310236 | 1.818825 | 1.336560 | 0.001534 | 0.001483 | 0.001507 |
| time_traits.test | LINK | 0.154660 | 0.320195 | 0.371598 | — | — | — |
| time_traits_select.test | LINK | 0.156330 | 0.320431 | 0.369791 | — | — | — |
| ts_buffer.test | LINK | 0.151525 | 0.544912 | 0.390871 | — | — | — |
| ts_buffer_select.test | LINK | 0.151855 | 0.549469 | 0.387014 | — | — | — |
| ts_executor.test | LINK | 0.221147 | 0.764837 | 0.614672 | — | — | — |
| ts_executor_select.test | LINK | 0.225475 | 0.805355 | 0.738404 | — | — | — |
| ts_internet.test | LINK | 0.243341 | 0.835482 | 0.958107 | — | — | — |
| ts_internet_select.test | LINK | 0.241610 | 0.854049 | 1.175719 | — | — | — |
| ts_io_context.test | LINK | 0.194152 | 0.640975 | 0.770621 | — | — | — |
| ts_io_context_select.test | LINK | 0.202609 | 0.677097 | 0.967799 | — | — | — |
| ts_net.test | LINK | 0.282052 | 0.999800 | 1.549944 | — | — | — |
| ts_net_select.test | LINK | 0.291545 | 1.031841 | 1.578508 | — | — | — |
| ts_netfwd.test | LINK | 0.283017 | 1.007080 | 1.548442 | — | — | — |
| ts_netfwd_select.test | LINK | 0.290627 | 1.025495 | 1.584529 | — | — | — |
| ts_socket.test | LINK | 0.235820 | 0.788658 | 1.181814 | — | — | — |
| ts_socket_select.test | LINK | 0.237475 | 0.817095 | 1.197948 | — | — | — |
| ts_timer.test | LINK | 0.205607 | 0.709308 | 1.019395 | — | — | — |
| ts_timer_select.test | LINK | 0.212795 | 0.720550 | 1.053593 | — | — | — |
| use_awaitable.test | LINK | 0.068880 | 0.235637 | 0.287004 | — | — | — |
| use_awaitable_select.test | LINK | 0.071826 | 0.233339 | 0.290175 | — | — | — |
| wait_traits.test | LINK | 0.068546 | 0.234071 | 0.283626 | — | — | — |
| wait_traits_select.test | LINK | 0.069713 | 0.234854 | 0.286011 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.069963 | 0.232126 | 0.282423 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.073389 | 0.229531 | 0.284382 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.068912 | 0.233810 | 0.286060 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.069270 | 0.236099 | 0.297142 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.070040 | 0.233811 | 0.290725 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.068714 | 0.236105 | 0.286308 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.067650 | 0.232641 | 0.285157 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.069062 | 0.234484 | 0.286608 | — | — | — |
| windows_object_handle.test | LINK | 0.199584 | 0.647753 | 0.766516 | — | — | — |
| windows_object_handle_select.test | LINK | 0.208795 | 0.685660 | 0.970383 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.207767 | 0.689774 | 0.858839 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.213178 | 0.730659 | 1.060065 | — | — | — |
| windows_random_access_handle.test | LINK | 0.196136 | 0.644078 | 0.776971 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.202820 | 0.682068 | 0.979849 | — | — | — |
| windows_stream_handle.test | LINK | 0.194304 | 0.649342 | 0.792541 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.206779 | 0.693358 | 0.979582 | — | — | — |
| writable_pipe.test | LINK | 0.374875 | 2.915655 | 2.507591 | — | — | — |
| writable_pipe_select.test | LINK | 0.385601 | 3.038279 | 2.652420 | — | — | — |
| write.test | RUN | 1.498726 | 15.184520 | 13.727150 | 0.001724 | 0.001664 | 0.001748 |
| write_select.test | RUN | 1.605587 | 15.116150 | 13.770626 | 0.001806 | 0.001663 | 0.001712 |
| write_at.test | RUN | 1.663389 | 20.245600 | 17.282536 | 0.001857 | 0.001732 | 0.001883 |
| write_at_select.test | RUN | 1.682225 | 19.884178 | 17.423390 | 0.001866 | 0.001868 | 0.001778 |
| any_executor.test | RUN | 0.656827 | 6.645704 | 5.620880 | 0.001641 | 0.001567 | 0.001366 |
| blocking.test | RUN | 1.480908 | 8.780301 | 11.384208 | 0.003190 | 0.003048 | 0.003153 |
| blocking_adaptation.test | RUN | 0.732167 | 3.776586 | 5.099161 | 0.002072 | 0.001994 | 0.002060 |
| context_as.test | RUN | 0.425936 | 2.612190 | 1.727163 | 0.001365 | 0.001344 | 0.001257 |
| executor.test | RUN | 0.106241 | 0.243633 | 0.308849 | 0.001144 | 0.001302 | 0.001072 |
| inline_exception_handling.test | RUN | 1.437250 | 8.401293 | 10.736151 | 0.003339 | 0.002255 | 0.002320 |
| invocable_archetype.test | RUN | 0.104020 | 0.234555 | 0.305856 | 0.001117 | 0.001194 | 0.001073 |
| mapping.test | RUN | 1.358160 | 8.015747 | 11.443673 | 0.002410 | 0.002458 | 0.002397 |
| outstanding_work.test | RUN | 0.679246 | 3.504105 | 4.903524 | 0.002142 | 0.001971 | 0.001997 |
| prefer_only.test | RUN | 0.220767 | 1.405751 | 1.080406 | 0.001228 | 0.001348 | 0.001252 |
| relationship.test | RUN | 0.553666 | 3.485167 | 4.766255 | 0.001490 | 0.002020 | 0.001448 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.008×, 0.997× | 1.013× |
| clang | 1.011× | 1.005×, 1.017× | 0.966× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 8 | 0.001205s | 0.001198s | 0.001173s | byte equality observed |
| any_completion_executor_select.test | 6 | 0.001214s | 0.001198s | 0.001205s | byte equality observed |
| any_completion_handler.test | 10 | 0.001014s | 0.001009s | 0.001004s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001012s | 0.001007s | 0.000990s | byte equality observed |
| any_io_executor.test | 4 | 0.001191s | 0.001198s | 0.001201s | byte equality observed |
| any_io_executor_select.test | 6 | 0.001209s | 0.001202s | 0.001180s | byte equality observed |
| append.test | 10 | 0.000969s | 0.000968s | 0.000951s | byte equality observed |
| append_select.test | 10 | 0.000943s | 0.000950s | 0.000948s | byte equality observed |
| as_tuple.test | 10 | 0.001023s | 0.000996s | 0.001011s | byte equality observed |
| as_tuple_select.test | 10 | 0.000953s | 0.000956s | 0.000929s | byte equality observed |
| bind_allocator.test | 1 | 0.001318s | 0.001370s | 0.001270s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001117s | 0.001132s | 0.001077s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000794s | 0.000877s | 0.000815s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000778s | 0.000786s | 0.000760s | byte equality observed |
| bind_executor.test | 1 | 0.001295s | 0.001446s | 0.001213s | byte equality observed |
| bind_executor_select.test | 1 | 0.001276s | 0.001497s | 0.001235s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000864s | 0.000884s | 0.000847s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000849s | 0.000843s | 0.000847s | byte equality observed |
| buffer.test | 10 | 0.000817s | 0.000814s | 0.000823s | byte equality observed |
| buffer_select.test | 10 | 0.000822s | 0.000803s | 0.000808s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001038s | 0.001006s | 0.001025s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001017s | 0.001003s | 0.001010s | byte equality observed |
| buffered_stream.test | 10 | 0.001023s | 0.000998s | 0.001008s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001003s | 0.000997s | 0.000973s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001010s | 0.000998s | 0.000982s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000986s | 0.000984s | 0.000979s | byte equality observed |
| buffers_iterator.test | 10 | 0.000797s | 0.000800s | 0.000801s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000755s | 0.000737s | 0.000751s | byte equality observed |
| cancel_after.test | 1 | 0.002267s | 0.002474s | 0.002284s | byte equality observed |
| cancel_after_select.test | 1 | 0.002115s | 0.002184s | 0.002006s | byte equality observed |
| cancel_at.test | 1 | 0.002484s | 0.002854s | 0.002457s | byte equality observed |
| cancel_at_select.test | 1 | 0.002427s | 0.002471s | 0.002149s | byte equality observed |
| co_composed.test | 10 | 0.000783s | 0.000793s | 0.000801s | byte equality observed |
| co_composed_select.test | 10 | 0.000761s | 0.000769s | 0.000762s | byte equality observed |
| compose.test | 1 | 0.001243s | 0.001329s | 0.001174s | byte equality observed |
| compose_select.test | 1 | 0.001102s | 0.001099s | 0.001067s | byte equality observed |
| composed.test | 1 | 0.001318s | 0.001459s | 0.001196s | byte equality observed |
| composed_select.test | 1 | 0.001132s | 0.001242s | 0.001071s | byte equality observed |
| config.test | 10 | 0.000854s | 0.000878s | 0.000813s | byte equality observed |
| config_select.test | 10 | 0.000847s | 0.000874s | 0.000872s | byte equality observed |
| connect_pipe.test | 10 | 0.000874s | 0.000870s | 0.000840s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000868s | 0.000855s | 0.000858s | byte equality observed |
| consign.test | 10 | 0.000840s | 0.000878s | 0.000857s | byte equality observed |
| consign_select.test | 10 | 0.000794s | 0.000798s | 0.000763s | byte equality observed |
| deadline_timer.test | 1 | 0.002004s | 0.002104s | 0.001992s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001767s | 0.001797s | 0.001742s | byte equality observed |
| deferred.test | 10 | 0.000773s | 0.000798s | 0.000744s | byte equality observed |
| deferred_select.test | 10 | 0.000740s | 0.000740s | 0.000726s | byte equality observed |
| disposition.test | 10 | 0.000770s | 0.000788s | 0.000762s | byte equality observed |
| disposition_select.test | 10 | 0.000762s | 0.000782s | 0.000771s | byte equality observed |
| error.test | 10 | 0.000749s | 0.000762s | 0.000760s | byte equality observed |
| error_select.test | 10 | 0.000747s | 0.000766s | 0.000747s | byte equality observed |
| inline_executor.test | 10 | 0.000757s | 0.000756s | 0.000753s | byte equality observed |
| inline_executor_select.test | 10 | 0.000756s | 0.000762s | 0.000759s | byte equality observed |
| inline_or_executor.test | 10 | 0.000762s | 0.000781s | 0.000764s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000757s | 0.000774s | 0.000762s | byte equality observed |
| io_context.test | 1 | 0.001670s | 0.001732s | 0.001698s | byte equality observed |
| io_context_select.test | 1 | 0.001674s | 0.001772s | 0.001656s | byte equality observed |
| io_context_strand.test | 1 | 0.001929s | 0.001878s | 0.001918s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001568s | 0.001636s | 0.001477s | byte equality observed |
| ip_host_name.test | 10 | 0.000828s | 0.000825s | 0.000833s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000759s | 0.000751s | 0.000757s | byte equality observed |
| ip_icmp.test | 10 | 0.000774s | 0.000775s | 0.000768s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000778s | 0.000774s | 0.000756s | byte equality observed |
| ip_multicast.test | 10 | 0.000845s | 0.000837s | 0.000830s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000822s | 0.000816s | 0.000810s | byte equality observed |
| ip_tcp.test | 10 | 0.001043s | 0.001042s | 0.001033s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001003s | 0.001011s | 0.001004s | byte equality observed |
| ip_udp.test | 10 | 0.000853s | 0.000852s | 0.000839s | byte equality observed |
| ip_udp_select.test | 10 | 0.000838s | 0.000844s | 0.000829s | byte equality observed |
| ip_unicast.test | 10 | 0.000807s | 0.000808s | 0.000797s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000798s | 0.000798s | 0.000785s | byte equality observed |
| ip_v6_only.test | 10 | 0.000810s | 0.000813s | 0.000799s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000801s | 0.000796s | 0.000790s | byte equality observed |
| is_read_buffered.test | 10 | 0.000742s | 0.000732s | 0.000740s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000737s | 0.000722s | 0.000727s | byte equality observed |
| is_write_buffered.test | 10 | 0.000734s | 0.000728s | 0.000744s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000747s | 0.000739s | 0.000739s | byte equality observed |
| prepend.test | 10 | 0.000795s | 0.000798s | 0.000789s | byte equality observed |
| prepend_select.test | 10 | 0.000780s | 0.000793s | 0.000783s | byte equality observed |
| read.test | 10 | 0.001086s | 0.001131s | 0.001058s | byte equality observed |
| read_at.test | 10 | 0.001299s | 0.001429s | 0.001298s | byte equality observed |
| read_at_select.test | 10 | 0.001301s | 0.001446s | 0.001295s | byte equality observed |
| read_select.test | 10 | 0.001092s | 0.001142s | 0.001063s | byte equality observed |
| read_until.test | 10 | 0.000899s | 0.000930s | 0.000873s | byte equality observed |
| read_until_select.test | 10 | 0.000930s | 0.000937s | 0.000874s | byte equality observed |
| recycling_allocator.test | 10 | 0.000807s | 0.000787s | 0.000746s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000790s | 0.000804s | 0.000791s | byte equality observed |
| signal_set.test | 10 | 0.000820s | 0.000844s | 0.000825s | byte equality observed |
| signal_set_select.test | 10 | 0.000823s | 0.000830s | 0.000827s | byte equality observed |
| socket_base.test | 10 | 0.000901s | 0.000902s | 0.000888s | byte equality observed |
| socket_base_select.test | 10 | 0.000873s | 0.000905s | 0.000866s | byte equality observed |
| spawn.test | 10 | 0.000979s | 0.000963s | 0.000942s | byte equality observed |
| spawn_select.test | 10 | 0.000954s | 0.000966s | 0.000938s | byte equality observed |
| static_thread_pool.test | 10 | 0.000812s | 0.000782s | 0.000801s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000759s | 0.000752s | 0.000769s | byte equality observed |
| strand.test | 1 | 0.001681s | 0.001579s | 0.001618s | byte equality observed |
| strand_select.test | 1 | 0.001380s | 0.001389s | 0.001461s | byte equality observed |
| streambuf.test | 10 | 0.000856s | 0.000871s | 0.000849s | byte equality observed |
| streambuf_select.test | 10 | 0.000828s | 0.000837s | 0.000835s | byte equality observed |
| thread_pool.test | 10 | 0.001538s | 0.001550s | 0.001526s | byte equality observed |
| thread_pool_select.test | 10 | 0.001516s | 0.001576s | 0.001548s | byte equality observed |
| write.test | 10 | 0.001181s | 0.001168s | 0.001160s | byte equality observed |
| write_at.test | 10 | 0.001272s | 0.001303s | 0.001268s | byte equality observed |
| write_at_select.test | 10 | 0.001286s | 0.001284s | 0.001261s | byte equality observed |
| write_select.test | 10 | 0.001181s | 0.001139s | 0.001149s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
