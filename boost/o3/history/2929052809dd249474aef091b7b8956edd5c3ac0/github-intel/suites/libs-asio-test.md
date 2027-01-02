# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.613393 | 3.487462 | 3.056846 | 0.002069 | 0.001701 | 0.001803 |
| any_completion_executor_select.test | RUN | 0.624568 | 3.470230 | 3.216797 | 0.001876 | 0.001617 | 0.002036 |
| any_completion_handler.test | RUN | 0.635545 | 3.220863 | 2.791112 | 0.001775 | 0.001418 | 0.001555 |
| any_completion_handler_select.test | RUN | 0.646515 | 3.289910 | 2.976061 | 0.001429 | 0.001494 | 0.001398 |
| any_io_executor.test | RUN | 0.631266 | 3.715410 | 3.318573 | 0.001841 | 0.001788 | 0.002000 |
| any_io_executor_select.test | RUN | 0.648645 | 3.624141 | 3.421762 | 0.001530 | 0.001749 | 0.001589 |
| append.test | RUN | 0.542127 | 2.967967 | 2.482096 | 0.001498 | 0.001585 | 0.001458 |
| append_select.test | RUN | 0.554767 | 3.051379 | 2.509013 | 0.001419 | 0.001430 | 0.001360 |
| as_tuple.test | RUN | 0.716449 | 3.611971 | 3.531350 | 0.001548 | 0.001492 | 0.001573 |
| as_tuple_select.test | RUN | 0.725611 | 3.565494 | 3.537504 | 0.001388 | 0.001397 | 0.001703 |
| associated_allocator.test | LINK | 0.137030 | 0.294312 | 0.361918 | — | — | — |
| associated_allocator_select.test | LINK | 0.136953 | 0.290371 | 0.369269 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.153815 | 0.315965 | 0.396656 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.152418 | 0.318457 | 0.402197 | — | — | — |
| associated_executor.test | LINK | 0.220053 | 0.552412 | 0.651529 | — | — | — |
| associated_executor_select.test | LINK | 0.216918 | 0.549350 | 0.658195 | — | — | — |
| associated_immediate_executor.test | LINK | 0.199794 | 0.516243 | 0.602756 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.200329 | 0.512656 | 0.600598 | — | — | — |
| associator.test | LINK | 0.112509 | 0.247007 | 0.310249 | — | — | — |
| associator_select.test | LINK | 0.111348 | 0.245902 | 0.316026 | — | — | — |
| awaitable.test | LINK | 0.109121 | 0.241878 | 0.306096 | — | — | — |
| awaitable_select.test | LINK | 0.113831 | 0.246874 | 0.301959 | — | — | — |
| basic_datagram_socket.test | LINK | 0.347190 | 0.778803 | 1.160643 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.353901 | 0.792968 | 1.202294 | — | — | — |
| basic_deadline_timer.test | LINK | 0.411119 | 0.927586 | 1.327932 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.428468 | 0.924829 | 1.361411 | — | — | — |
| basic_file.test | LINK | 0.111739 | 0.249089 | 0.305248 | — | — | — |
| basic_file_select.test | LINK | 0.109216 | 0.239753 | 0.297883 | — | — | — |
| basic_random_access_file.test | LINK | 0.111616 | 0.243237 | 0.295889 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.112086 | 0.240870 | 0.304289 | — | — | — |
| basic_raw_socket.test | LINK | 0.349068 | 0.774990 | 1.149494 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.355141 | 0.794831 | 1.177669 | — | — | — |
| basic_readable_pipe.test | LINK | 0.333654 | 0.733377 | 1.004047 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.357990 | 0.779234 | 1.215241 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.351167 | 0.779235 | 1.165724 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.360365 | 0.802817 | 1.185620 | — | — | — |
| basic_signal_set.test | LINK | 0.323632 | 0.710850 | 0.911762 | — | — | — |
| basic_signal_set_select.test | LINK | 0.347372 | 0.768821 | 1.135607 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.354854 | 0.784784 | 1.159672 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.366526 | 0.797767 | 1.198149 | — | — | — |
| basic_stream_file.test | LINK | 0.111730 | 0.246910 | 0.309311 | — | — | — |
| basic_stream_file_select.test | LINK | 0.111465 | 0.245752 | 0.307446 | — | — | — |
| basic_stream_socket.test | LINK | 0.346746 | 0.775271 | 1.151632 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.365808 | 0.797096 | 1.196068 | — | — | — |
| basic_streambuf.test | LINK | 0.167104 | 0.348129 | 0.445221 | — | — | — |
| basic_streambuf_select.test | LINK | 0.168660 | 0.350710 | 0.453108 | — | — | — |
| basic_waitable_timer.test | LINK | 0.329006 | 0.729239 | 1.076721 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.339471 | 0.751339 | 1.114522 | — | — | — |
| basic_writable_pipe.test | LINK | 0.339652 | 0.731878 | 1.004528 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.353070 | 0.792754 | 1.218461 | — | — | — |
| bind_allocator.test | RUN | 0.591517 | 3.047976 | 2.741448 | 0.002104 | 0.001861 | 0.001908 |
| bind_allocator_select.test | RUN | 0.601545 | 3.072574 | 2.754020 | 0.001568 | 0.001470 | 0.001975 |
| bind_cancellation_slot.test | RUN | 0.603285 | 3.067471 | 2.784587 | 0.001141 | 0.001020 | 0.001061 |
| bind_cancellation_slot_select.test | RUN | 0.612166 | 3.097300 | 2.716578 | 0.001145 | 0.001044 | 0.001118 |
| bind_executor.test | RUN | 0.405259 | 2.102568 | 1.781136 | 0.001914 | 0.001720 | 0.001826 |
| bind_executor_select.test | RUN | 0.413949 | 2.127082 | 1.769330 | 0.001736 | 0.001561 | 0.001710 |
| bind_immediate_executor.test | RUN | 0.301875 | 1.708638 | 1.128951 | 0.001092 | 0.001060 | 0.001094 |
| bind_immediate_executor_select.test | RUN | 0.311483 | 1.676956 | 1.267950 | 0.001060 | 0.001074 | 0.001058 |
| buffer.test | RUN | 0.193668 | 0.710688 | 0.660143 | 0.001063 | 0.000922 | 0.001017 |
| buffer_select.test | RUN | 0.193543 | 0.708258 | 0.653423 | 0.001069 | 0.000952 | 0.000987 |
| buffer_registration.test | LINK | 0.140598 | 0.346874 | 0.383296 | — | — | — |
| buffer_registration_select.test | LINK | 0.140202 | 0.345839 | 0.382518 | — | — | — |
| buffered_read_stream.test | RUN | 0.705200 | 4.667988 | 3.980200 | 0.001347 | 0.001747 | 0.001871 |
| buffered_read_stream_select.test | RUN | 0.712833 | 4.749952 | 4.120323 | 0.001333 | 0.001730 | 0.001777 |
| buffered_stream.test | RUN | 1.036416 | 7.430514 | 7.120357 | 0.001639 | 0.001691 | 0.002076 |
| buffered_stream_select.test | RUN | 1.092015 | 7.408788 | 6.864816 | 0.001831 | 0.001692 | 0.001628 |
| buffered_write_stream.test | RUN | 1.210697 | 6.394479 | 6.083603 | 0.001746 | 0.001798 | 0.001672 |
| buffered_write_stream_select.test | RUN | 1.219632 | 6.510873 | 5.864797 | 0.001823 | 0.001754 | 0.001832 |
| buffers_iterator.test | RUN | 0.252312 | 0.558931 | 0.921384 | 0.001535 | 0.001156 | 0.001221 |
| buffers_iterator_select.test | RUN | 0.253727 | 0.557824 | 0.909334 | 0.001452 | 0.001211 | 0.001259 |
| cancel_after.test | RUN | 0.943042 | 4.981537 | 4.366472 | 0.003436 | 0.003330 | 0.003873 |
| cancel_after_select.test | RUN | 0.955332 | 4.947009 | 4.289013 | 0.004340 | 0.003380 | 0.003660 |
| cancel_at.test | RUN | 0.936605 | 4.410626 | 4.186693 | 0.003747 | 0.003054 | 0.003566 |
| cancel_at_select.test | RUN | 0.929272 | 4.304826 | 4.167349 | 0.003610 | 0.003042 | 0.002932 |
| cancellation_signal.test | LINK | 0.098170 | 0.203046 | 0.239088 | — | — | — |
| cancellation_signal_select.test | LINK | 0.098749 | 0.202040 | 0.241947 | — | — | — |
| cancellation_state.test | LINK | 0.098714 | 0.202968 | 0.357240 | — | — | — |
| cancellation_state_select.test | LINK | 0.120396 | 0.200855 | 0.365936 | — | — | — |
| cancellation_type.test | LINK | 0.098502 | 0.160593 | 0.302312 | — | — | — |
| cancellation_type_select.test | LINK | 0.105892 | 0.158011 | 0.296666 | — | — | — |
| co_composed.test | RUN | 0.112431 | 0.162103 | 0.306350 | 0.001580 | 0.000877 | 0.001237 |
| co_composed_select.test | RUN | 0.109513 | 0.159731 | 0.301150 | 0.001509 | 0.001141 | 0.001047 |
| co_spawn.test | LINK | 0.112583 | 0.170832 | 0.303844 | — | — | — |
| co_spawn_select.test | LINK | 0.113360 | 0.227733 | 0.298275 | — | — | — |
| completion_condition.test | LINK | 0.145203 | 0.376641 | 0.405653 | — | — | — |
| completion_condition_select.test | LINK | 0.141134 | 0.375386 | 0.408168 | — | — | — |
| compose.test | RUN | 0.723968 | 3.797772 | 3.449421 | 0.002136 | 0.001800 | 0.001707 |
| compose_select.test | RUN | 0.747084 | 3.724204 | 3.424166 | 0.002048 | 0.002059 | 0.001922 |
| composed.test | RUN | 0.698950 | 3.748170 | 3.311559 | 0.001818 | 0.001641 | 0.001504 |
| composed_select.test | RUN | 0.708857 | 3.656801 | 3.296057 | 0.001806 | 0.001453 | 0.001714 |
| config.test | RUN | 0.351462 | 2.367755 | 1.425781 | 0.001655 | 0.001474 | 0.001414 |
| config_select.test | RUN | 0.381630 | 2.507002 | 1.581613 | 0.001649 | 0.001462 | 0.001386 |
| connect.test | LINK | 1.345115 | 8.116528 | 7.225114 | — | — | — |
| connect_select.test | LINK | 1.327637 | 8.066213 | 7.238940 | — | — | — |
| connect_pipe.test | RUN | 0.617854 | 3.044244 | 2.635316 | 0.001414 | 0.001611 | 0.001527 |
| connect_pipe_select.test | RUN | 0.643755 | 3.169968 | 2.839275 | 0.001618 | 0.001530 | 0.001501 |
| consign.test | RUN | 0.540802 | 2.986620 | 2.457580 | 0.001613 | 0.001492 | 0.001400 |
| consign_select.test | RUN | 0.543425 | 3.034102 | 2.428842 | 0.001541 | 0.001548 | 0.001304 |
| coroutine.test | LINK | 0.116049 | 0.285512 | 0.339093 | — | — | — |
| coroutine_select.test | LINK | 0.117480 | 0.280655 | 0.331323 | — | — | — |
| deadline_timer.test | RUN | 0.792918 | 3.859313 | 3.469560 | 0.003141 | 0.003243 | 0.003144 |
| deadline_timer_select.test | RUN | 0.793279 | 3.842661 | 3.478085 | 0.002710 | 0.002591 | 0.002894 |
| deferred.test | RUN | 0.120077 | 0.257714 | 0.321174 | 0.001555 | 0.001333 | 0.001162 |
| deferred_select.test | RUN | 0.120662 | 0.261859 | 0.323386 | 0.001528 | 0.001359 | 0.001333 |
| detached.test | LINK | 0.137886 | 0.291591 | 0.363220 | — | — | — |
| detached_select.test | LINK | 0.141391 | 0.287827 | 0.362484 | — | — | — |
| disposition.test | RUN | 0.196044 | 0.711862 | 0.672213 | 0.001053 | 0.001345 | 0.001419 |
| disposition_select.test | RUN | 0.163881 | 0.707623 | 0.669811 | 0.001085 | 0.001340 | 0.001404 |
| error.test | RUN | 0.122143 | 0.686299 | 0.601894 | 0.001002 | 0.001561 | 0.001469 |
| error_select.test | RUN | 0.123462 | 0.685270 | 0.596733 | 0.001047 | 0.001356 | 0.001447 |
| file_base.test | LINK | 0.150593 | 0.562671 | 0.670833 | — | — | — |
| file_base_select.test | LINK | 0.151630 | 0.563105 | 0.652997 | — | — | — |
| fwd_first.test | LINK | 0.355157 | 0.954568 | 1.181538 | — | — | — |
| fwd_last.test | LINK | 0.351861 | 0.873207 | 1.165317 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.130472 | 0.324306 | 0.416631 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.128737 | 0.324369 | 0.413649 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.602773 | 3.034371 | 2.478494 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.581972 | 3.139240 | 2.448810 | — | — | — |
| generic_raw_protocol.test | LINK | 0.588606 | 3.022640 | 2.512170 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.577762 | 3.104467 | 2.479725 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.507965 | 2.539882 | 2.107137 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.509737 | 2.576456 | 2.095574 | — | — | — |
| generic_stream_protocol.test | LINK | 0.545927 | 2.764944 | 2.294768 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.539521 | 2.845037 | 2.276547 | — | — | — |
| high_resolution_timer.test | LINK | 0.220990 | 0.487713 | 0.657483 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.225764 | 0.494159 | 0.669095 | — | — | — |
| immediate.test | LINK | 0.151426 | 0.372962 | 0.404477 | — | — | — |
| immediate_select.test | LINK | 0.150602 | 0.367940 | 0.403474 | — | — | — |
| inline_executor.test | RUN | 0.188476 | 0.581694 | 0.613180 | 0.000996 | 0.001015 | 0.001013 |
| inline_executor_select.test | RUN | 0.187880 | 0.584344 | 0.609380 | 0.000977 | 0.000972 | 0.000906 |
| inline_or_executor.test | RUN | 0.323065 | 1.790053 | 1.237679 | 0.001028 | 0.001030 | 0.000981 |
| inline_or_executor_select.test | RUN | 0.332288 | 1.826666 | 1.342289 | 0.000982 | 0.000986 | 0.000938 |
| io_context.test | RUN | 0.479911 | 2.751292 | 2.168542 | 0.002051 | 0.001914 | 0.001829 |
| io_context_select.test | RUN | 0.488765 | 2.699394 | 2.159690 | 0.001775 | 0.002037 | 0.001995 |
| io_context_strand.test | RUN | 0.443774 | 2.291278 | 1.889715 | 0.001958 | 0.001685 | 0.001769 |
| io_context_strand_select.test | RUN | 0.452931 | 2.247855 | 1.887136 | 0.001842 | 0.001627 | 0.001797 |
| ip_address.test | LINK | 0.157191 | 0.518852 | 0.519797 | — | — | — |
| ip_address_select.test | LINK | 0.157200 | 0.517845 | 0.520274 | — | — | — |
| ip_address_v4.test | LINK | 0.158233 | 0.548012 | 0.653235 | — | — | — |
| ip_address_v4_select.test | LINK | 0.158724 | 0.544738 | 0.748510 | — | — | — |
| ip_address_v6.test | LINK | 0.196642 | 0.723321 | 1.142786 | — | — | — |
| ip_address_v6_select.test | LINK | 0.197832 | 0.720094 | 1.111235 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.134338 | 0.344648 | 0.714965 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.134808 | 0.340927 | 0.720435 | — | — | — |
| ip_basic_resolver.test | LINK | 0.224782 | 0.493341 | 1.072776 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.231944 | 0.504119 | 1.093103 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.074437 | 0.226224 | 0.300807 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.075108 | 0.166320 | 0.301727 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.136147 | 0.495298 | 0.687086 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.136282 | 0.502097 | 0.695576 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.130205 | 0.450225 | 0.679914 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.130413 | 0.487794 | 0.671648 | — | — | — |
| ip_host_name.test | RUN | 0.139462 | 0.659776 | 0.752936 | 0.001005 | 0.001462 | 0.001409 |
| ip_host_name_select.test | RUN | 0.138744 | 0.666761 | 0.759236 | 0.001103 | 0.001456 | 0.001493 |
| ip_icmp.test | RUN | 0.744969 | 6.428399 | 5.165511 | 0.001051 | 0.001198 | 0.001402 |
| ip_icmp_select.test | RUN | 0.734311 | 6.608074 | 5.003617 | 0.001044 | 0.001393 | 0.001646 |
| ip_multicast.test | RUN | 0.412153 | 3.199614 | 2.832543 | 0.001123 | 0.001446 | 0.001361 |
| ip_multicast_select.test | RUN | 0.421588 | 3.146425 | 2.816850 | 0.001062 | 0.001380 | 0.001345 |
| ip_resolver_query_base.test | LINK | 0.086052 | 0.265076 | 0.317354 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.085492 | 0.266420 | 0.321775 | — | — | — |
| ip_tcp.test | RUN | 1.102985 | 9.509290 | 7.864957 | 0.001307 | 0.002032 | 0.001844 |
| ip_tcp_select.test | RUN | 1.094270 | 9.881560 | 7.679468 | 0.001416 | 0.002051 | 0.001652 |
| ip_udp.test | RUN | 0.795415 | 6.784120 | 5.432413 | 0.001138 | 0.001675 | 0.001532 |
| ip_udp_select.test | RUN | 0.780568 | 6.893669 | 5.289387 | 0.001126 | 0.001659 | 0.001713 |
| ip_unicast.test | RUN | 0.378672 | 2.909727 | 2.509719 | 0.001069 | 0.001553 | 0.001524 |
| ip_unicast_select.test | RUN | 0.381739 | 2.955225 | 2.489290 | 0.001046 | 0.001495 | 0.001367 |
| ip_v6_only.test | RUN | 0.387758 | 3.041393 | 2.592502 | 0.001124 | 0.001528 | 0.001346 |
| ip_v6_only_select.test | RUN | 0.394681 | 3.109390 | 2.570999 | 0.001076 | 0.001447 | 0.001415 |
| is_read_buffered.test | RUN | 0.262869 | 0.888754 | 1.309310 | 0.000976 | 0.001348 | 0.001189 |
| is_read_buffered_select.test | RUN | 0.267957 | 0.910992 | 1.347124 | 0.000962 | 0.001368 | 0.001330 |
| is_write_buffered.test | RUN | 0.264225 | 0.881518 | 1.299214 | 0.000922 | 0.001395 | 0.001385 |
| is_write_buffered_select.test | RUN | 0.269274 | 0.910534 | 1.334391 | 0.000932 | 0.001391 | 0.001212 |
| local_basic_endpoint.test | LINK | 0.129123 | 0.493284 | 0.680047 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.129538 | 0.496084 | 0.684402 | — | — | — |
| local_connect_pair.test | LINK | 0.363019 | 2.984588 | 2.359744 | — | — | — |
| local_connect_pair_select.test | LINK | 0.366170 | 2.926176 | 2.345133 | — | — | — |
| local_datagram_protocol.test | LINK | 0.493066 | 3.905783 | 3.307732 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.499444 | 3.931193 | 3.228798 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.513237 | 3.843877 | 3.309604 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.516054 | 3.888962 | 3.307436 | — | — | — |
| local_stream_protocol.test | LINK | 0.469192 | 3.638474 | 3.125104 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.475037 | 3.661180 | 3.097209 | — | — | — |
| placeholders.test | LINK | 0.081175 | 0.268531 | 0.326116 | — | — | — |
| placeholders_select.test | LINK | 0.081004 | 0.268524 | 0.324106 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.232561 | 0.753548 | 0.995158 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.240798 | 0.794379 | 1.206425 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.235745 | 0.749378 | 0.995115 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.245819 | 0.788158 | 1.195600 | — | — | — |
| posix_descriptor_base.test | LINK | 0.131954 | 0.280642 | 0.323371 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.131141 | 0.276712 | 0.323961 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.716518 | 3.688226 | 3.191642 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.720493 | 3.738847 | 3.214771 | — | — | — |
| prepend.test | RUN | 0.541105 | 2.977402 | 2.512325 | 0.001438 | 0.001468 | 0.001365 |
| prepend_select.test | RUN | 0.551155 | 3.033748 | 2.448641 | 0.001252 | 0.001581 | 0.001462 |
| random_access_file.test | LINK | 0.302350 | 0.665819 | 0.810036 | — | — | — |
| random_access_file_select.test | LINK | 0.307801 | 0.717614 | 1.015134 | — | — | — |
| read.test | RUN | 2.682284 | 18.844096 | 14.726800 | 0.002071 | 0.001928 | 0.002048 |
| read_select.test | RUN | 2.703018 | 18.731722 | 14.828626 | 0.002431 | 0.002008 | 0.001933 |
| read_at.test | RUN | 2.631299 | 24.973929 | 19.890900 | 0.002103 | 0.002433 | 0.002299 |
| read_at_select.test | RUN | 2.649197 | 24.911477 | 19.871599 | 0.002186 | 0.002268 | 0.002182 |
| read_until.test | RUN | 1.181255 | 7.331803 | 5.561510 | 0.001806 | 0.001515 | 0.001672 |
| read_until_select.test | RUN | 1.192509 | 7.360905 | 5.754805 | 0.001499 | 0.001749 | 0.001711 |
| readable_pipe.test | LINK | 0.549570 | 3.063506 | 2.488801 | — | — | — |
| readable_pipe_select.test | LINK | 0.571407 | 3.187240 | 2.640496 | — | — | — |
| recycling_allocator.test | RUN | 0.160348 | 0.428267 | 0.485142 | 0.000985 | 0.001222 | 0.001465 |
| recycling_allocator_select.test | RUN | 0.161720 | 0.422197 | 0.489084 | 0.001454 | 0.001502 | 0.001362 |
| redirect_disposition.test | LINK | 0.731768 | 4.267332 | 3.761268 | — | — | — |
| redirect_disposition_select.test | LINK | 0.735262 | 4.220098 | 3.754027 | — | — | — |
| redirect_error.test | LINK | 0.658923 | 3.556055 | 3.291920 | — | — | — |
| redirect_error_select.test | LINK | 0.668855 | 3.508216 | 3.281552 | — | — | — |
| registered_buffer.test | LINK | 0.154895 | 0.344408 | 0.434130 | — | — | — |
| registered_buffer_select.test | LINK | 0.152692 | 0.345608 | 0.435611 | — | — | — |
| signal_set.test | RUN | 0.533962 | 2.997675 | 2.311320 | 0.001378 | 0.001359 | 0.001384 |
| signal_set_select.test | RUN | 0.549878 | 3.080847 | 2.546740 | 0.001288 | 0.001546 | 0.001352 |
| signal_set_base.test | LINK | 0.124122 | 0.272491 | 0.307980 | — | — | — |
| signal_set_base_select.test | LINK | 0.123413 | 0.269493 | 0.311098 | — | — | — |
| socket_base.test | RUN | 0.693131 | 4.387370 | 3.480825 | 0.001655 | 0.001448 | 0.001443 |
| socket_base_select.test | RUN | 0.704825 | 4.260117 | 3.482318 | 0.001349 | 0.001620 | 0.001391 |
| spawn.test | RUN | 1.197752 | 7.315151 | 5.998109 | 0.001670 | 0.001659 | 0.001631 |
| spawn_select.test | RUN | 1.199058 | 7.241296 | 6.034450 | 0.001622 | 0.001784 | 0.001680 |
| static_thread_pool.test | RUN | 0.291922 | 0.654101 | 0.773617 | 0.001325 | 0.001331 | 0.001372 |
| static_thread_pool_select.test | RUN | 0.303770 | 0.702906 | 1.000635 | 0.001294 | 0.001298 | 0.001462 |
| steady_timer.test | LINK | 0.325185 | 0.732216 | 1.079537 | — | — | — |
| steady_timer_select.test | LINK | 0.330341 | 0.761058 | 1.109061 | — | — | — |
| strand.test | RUN | 0.733581 | 4.087560 | 3.655128 | 0.002194 | 0.002120 | 0.002415 |
| strand_select.test | RUN | 0.747954 | 4.047435 | 3.640707 | 0.001812 | 0.001636 | 0.002255 |
| stream_file.test | LINK | 0.306851 | 0.690226 | 0.807159 | — | — | — |
| stream_file_select.test | LINK | 0.316726 | 0.716288 | 1.021810 | — | — | — |
| streambuf.test | RUN | 0.171449 | 0.410198 | 0.570452 | 0.001018 | 0.000988 | 0.001342 |
| streambuf_select.test | RUN | 0.156853 | 0.375035 | 0.486237 | 0.000956 | 0.001008 | 0.001011 |
| system_timer.test | LINK | 0.471623 | 2.596745 | 2.387665 | — | — | — |
| system_timer_select.test | LINK | 0.479088 | 2.543190 | 2.151363 | — | — | — |
| system_context.test | LINK | 0.197760 | 0.433550 | 0.494871 | — | — | — |
| system_context_select.test | LINK | 0.207449 | 0.465787 | 0.623128 | — | — | — |
| system_executor.test | LINK | 0.271200 | 1.469209 | 1.006468 | — | — | — |
| system_executor_select.test | LINK | 0.282287 | 1.429825 | 1.110734 | — | — | — |
| this_coro.test | LINK | 0.075592 | 0.163051 | 0.190193 | — | — | — |
| this_coro_select.test | LINK | 0.074446 | 0.164702 | 0.193260 | — | — | — |
| thread_pool.test | RUN | 0.326058 | 1.888159 | 1.286552 | 0.001773 | 0.001676 | 0.001702 |
| thread_pool_select.test | RUN | 0.335763 | 1.894712 | 1.391417 | 0.001683 | 0.001643 | 0.001622 |
| time_traits.test | LINK | 0.165425 | 0.336411 | 0.394498 | — | — | — |
| time_traits_select.test | LINK | 0.163875 | 0.390302 | 0.391374 | — | — | — |
| ts_buffer.test | LINK | 0.161811 | 0.569226 | 0.423845 | — | — | — |
| ts_buffer_select.test | LINK | 0.161820 | 0.568536 | 0.416948 | — | — | — |
| ts_executor.test | LINK | 0.233727 | 0.808892 | 0.670270 | — | — | — |
| ts_executor_select.test | LINK | 0.243959 | 0.858072 | 0.882621 | — | — | — |
| ts_internet.test | LINK | 0.250238 | 0.864868 | 1.095881 | — | — | — |
| ts_internet_select.test | LINK | 0.255160 | 0.890985 | 1.243595 | — | — | — |
| ts_io_context.test | LINK | 0.203327 | 0.680083 | 0.793934 | — | — | — |
| ts_io_context_select.test | LINK | 0.209372 | 0.711644 | 1.011141 | — | — | — |
| ts_net.test | LINK | 0.299910 | 1.059309 | 1.609576 | — | — | — |
| ts_net_select.test | LINK | 0.304368 | 1.066460 | 1.637414 | — | — | — |
| ts_netfwd.test | LINK | 0.300636 | 1.042039 | 1.598642 | — | — | — |
| ts_netfwd_select.test | LINK | 0.306730 | 1.071607 | 1.660982 | — | — | — |
| ts_socket.test | LINK | 0.244761 | 0.822995 | 1.236619 | — | — | — |
| ts_socket_select.test | LINK | 0.245979 | 0.836225 | 1.252571 | — | — | — |
| ts_timer.test | LINK | 0.215676 | 0.725216 | 1.066887 | — | — | — |
| ts_timer_select.test | LINK | 0.220984 | 0.768239 | 1.096712 | — | — | — |
| use_awaitable.test | LINK | 0.073213 | 0.247678 | 0.302733 | — | — | — |
| use_awaitable_select.test | LINK | 0.072258 | 0.242101 | 0.303655 | — | — | — |
| wait_traits.test | LINK | 0.074558 | 0.249992 | 0.301140 | — | — | — |
| wait_traits_select.test | LINK | 0.073137 | 0.245765 | 0.298205 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.074386 | 0.241355 | 0.303687 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.075190 | 0.243782 | 0.304792 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.072762 | 0.244102 | 0.300311 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.074547 | 0.245418 | 0.299092 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.072968 | 0.244429 | 0.300158 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.073115 | 0.244916 | 0.302967 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.074907 | 0.246659 | 0.295771 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.073654 | 0.243242 | 0.303911 | — | — | — |
| windows_object_handle.test | LINK | 0.206007 | 0.668008 | 0.813251 | — | — | — |
| windows_object_handle_select.test | LINK | 0.213370 | 0.704197 | 1.015071 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.213829 | 0.701120 | 0.894679 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.222882 | 0.760458 | 1.097333 | — | — | — |
| windows_random_access_handle.test | LINK | 0.204577 | 0.677631 | 0.801816 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.213335 | 0.697552 | 1.020426 | — | — | — |
| windows_stream_handle.test | LINK | 0.204504 | 0.653502 | 0.811282 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.213161 | 0.726567 | 1.015312 | — | — | — |
| writable_pipe.test | LINK | 0.492968 | 3.026796 | 2.594971 | — | — | — |
| writable_pipe_select.test | LINK | 0.574265 | 3.135436 | 2.716952 | — | — | — |
| write.test | RUN | 2.598384 | 15.709236 | 14.539625 | 0.002086 | 0.001920 | 0.001935 |
| write_select.test | RUN | 2.625298 | 15.719317 | 14.702264 | 0.002074 | 0.002122 | 0.002107 |
| write_at.test | RUN | 2.594736 | 21.374982 | 18.558466 | 0.002538 | 0.001996 | 0.002228 |
| write_at_select.test | RUN | 2.603541 | 21.250460 | 18.660406 | 0.002426 | 0.002034 | 0.002177 |
| any_executor.test | RUN | 0.856431 | 6.821140 | 6.145482 | 0.001894 | 0.002061 | 0.002102 |
| blocking.test | RUN | 1.559916 | 9.130180 | 12.020459 | 0.003364 | 0.003205 | 0.003438 |
| blocking_adaptation.test | RUN | 0.799391 | 3.886220 | 5.269631 | 0.002126 | 0.002359 | 0.002266 |
| context_as.test | RUN | 0.453752 | 2.743063 | 1.844541 | 0.001152 | 0.001546 | 0.001555 |
| executor.test | RUN | 0.113183 | 0.244340 | 0.316369 | 0.001248 | 0.001499 | 0.001352 |
| inline_exception_handling.test | RUN | 1.513556 | 8.079088 | 11.195340 | 0.003430 | 0.002308 | 0.002461 |
| invocable_archetype.test | RUN | 0.110435 | 0.242036 | 0.321377 | 0.001464 | 0.001290 | 0.001322 |
| mapping.test | RUN | 1.588986 | 8.784313 | 11.938340 | 0.002421 | 0.002422 | 0.002504 |
| outstanding_work.test | RUN | 0.725051 | 3.553530 | 5.080490 | 0.002238 | 0.002136 | 0.002410 |
| prefer_only.test | RUN | 0.250592 | 1.448635 | 1.126227 | 0.001539 | 0.001509 | 0.001463 |
| relationship.test | RUN | 0.627928 | 3.584584 | 5.004961 | 0.001626 | 0.002280 | 0.001577 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.993×, 0.992× | 0.998× |
| clang | 0.990× | 0.991×, 0.989× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 2 | 0.001275s | 0.001204s | 0.001303s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001243s | 0.001219s | 0.001231s | byte equality observed |
| any_completion_handler.test | 10 | 0.001048s | 0.001025s | 0.001047s | byte equality observed |
| any_completion_handler_select.test | 9 | 0.001041s | 0.001036s | 0.001027s | byte equality observed |
| any_io_executor.test | 10 | 0.001256s | 0.001213s | 0.001264s | byte equality observed |
| any_io_executor_select.test | 5 | 0.001264s | 0.001214s | 0.001259s | byte equality observed |
| append.test | 10 | 0.000992s | 0.000985s | 0.000984s | byte equality observed |
| append_select.test | 10 | 0.000975s | 0.000983s | 0.000982s | byte equality observed |
| as_tuple.test | 10 | 0.001043s | 0.001029s | 0.001052s | byte equality observed |
| as_tuple_select.test | 10 | 0.000978s | 0.000957s | 0.000994s | byte equality observed |
| bind_allocator.test | 1 | 0.001555s | 0.001486s | 0.001510s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001241s | 0.001190s | 0.001240s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000922s | 0.000914s | 0.000912s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000819s | 0.000805s | 0.000813s | byte equality observed |
| bind_executor.test | 1 | 0.001563s | 0.001608s | 0.001553s | byte equality observed |
| bind_executor_select.test | 1 | 0.001787s | 0.001826s | 0.001779s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000914s | 0.000899s | 0.000891s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000886s | 0.000885s | 0.000856s | byte equality observed |
| buffer.test | 10 | 0.000858s | 0.000843s | 0.000855s | byte equality observed |
| buffer_select.test | 10 | 0.000840s | 0.000822s | 0.000834s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001041s | 0.001069s | 0.001054s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001030s | 0.001001s | 0.001023s | byte equality observed |
| buffered_stream.test | 10 | 0.001054s | 0.001033s | 0.001027s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001040s | 0.001011s | 0.001008s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001027s | 0.000994s | 0.001027s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000999s | 0.001022s | 0.001001s | byte equality observed |
| buffers_iterator.test | 10 | 0.000821s | 0.000820s | 0.000826s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000780s | 0.000798s | 0.000806s | byte equality observed |
| cancel_after.test | 1 | 0.003580s | 0.003524s | 0.003724s | byte equality observed |
| cancel_after_select.test | 1 | 0.003125s | 0.003075s | 0.003090s | byte equality observed |
| cancel_at.test | 1 | 0.003940s | 0.003862s | 0.003969s | byte equality observed |
| cancel_at_select.test | 1 | 0.003954s | 0.003628s | 0.003742s | byte equality observed |
| co_composed.test | 10 | 0.000861s | 0.000839s | 0.000848s | byte equality observed |
| co_composed_select.test | 10 | 0.000799s | 0.000794s | 0.000788s | byte equality observed |
| compose.test | 1 | 0.001612s | 0.001600s | 0.001563s | byte equality observed |
| compose_select.test | 1 | 0.001322s | 0.001293s | 0.001345s | byte equality observed |
| composed.test | 1 | 0.001865s | 0.001819s | 0.001950s | byte equality observed |
| composed_select.test | 1 | 0.001481s | 0.001441s | 0.001499s | byte equality observed |
| config.test | 10 | 0.000911s | 0.000913s | 0.000904s | byte equality observed |
| config_select.test | 10 | 0.000884s | 0.000909s | 0.000896s | byte equality observed |
| connect_pipe.test | 10 | 0.000914s | 0.000916s | 0.000889s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000886s | 0.000901s | 0.000878s | byte equality observed |
| consign.test | 10 | 0.000895s | 0.000891s | 0.000907s | byte equality observed |
| consign_select.test | 10 | 0.000846s | 0.000842s | 0.000814s | byte equality observed |
| deadline_timer.test | 1 | 0.002404s | 0.002165s | 0.002456s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002083s | 0.002014s | 0.002159s | byte equality observed |
| deferred.test | 10 | 0.000842s | 0.000812s | 0.000831s | byte equality observed |
| deferred_select.test | 10 | 0.000745s | 0.000747s | 0.000756s | byte equality observed |
| disposition.test | 10 | 0.000806s | 0.000803s | 0.000783s | byte equality observed |
| disposition_select.test | 10 | 0.000790s | 0.000791s | 0.000787s | byte equality observed |
| error.test | 10 | 0.000776s | 0.000757s | 0.000781s | byte equality observed |
| error_select.test | 10 | 0.000775s | 0.000763s | 0.000769s | byte equality observed |
| inline_executor.test | 10 | 0.000778s | 0.000788s | 0.000764s | byte equality observed |
| inline_executor_select.test | 10 | 0.000781s | 0.000776s | 0.000764s | byte equality observed |
| inline_or_executor.test | 10 | 0.000789s | 0.000787s | 0.000768s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000791s | 0.000790s | 0.000774s | byte equality observed |
| io_context.test | 1 | 0.001888s | 0.001808s | 0.001995s | byte equality observed |
| io_context_select.test | 1 | 0.002248s | 0.002195s | 0.002288s | byte equality observed |
| io_context_strand.test | 1 | 0.002261s | 0.002116s | 0.002217s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001828s | 0.001784s | 0.001857s | byte equality observed |
| ip_host_name.test | 10 | 0.000848s | 0.000850s | 0.000826s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000757s | 0.000759s | 0.000745s | byte equality observed |
| ip_icmp.test | 10 | 0.000784s | 0.000787s | 0.000770s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000781s | 0.000788s | 0.000769s | byte equality observed |
| ip_multicast.test | 10 | 0.000861s | 0.000857s | 0.000882s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000845s | 0.000840s | 0.000829s | byte equality observed |
| ip_tcp.test | 10 | 0.001062s | 0.001048s | 0.001057s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001022s | 0.001014s | 0.001016s | byte equality observed |
| ip_udp.test | 10 | 0.000872s | 0.000867s | 0.000864s | byte equality observed |
| ip_udp_select.test | 10 | 0.000855s | 0.000860s | 0.000855s | byte equality observed |
| ip_unicast.test | 10 | 0.000821s | 0.000818s | 0.000820s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000819s | 0.000813s | 0.000805s | byte equality observed |
| ip_v6_only.test | 10 | 0.000823s | 0.000820s | 0.000808s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000802s | 0.000809s | 0.000803s | byte equality observed |
| is_read_buffered.test | 10 | 0.000751s | 0.000753s | 0.000729s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000746s | 0.000739s | 0.000742s | byte equality observed |
| is_write_buffered.test | 10 | 0.000743s | 0.000746s | 0.000737s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000751s | 0.000750s | 0.000741s | byte equality observed |
| prepend.test | 10 | 0.000812s | 0.000823s | 0.000818s | byte equality observed |
| prepend_select.test | 10 | 0.000790s | 0.000794s | 0.000786s | byte equality observed |
| read.test | 10 | 0.001112s | 0.001128s | 0.001080s | byte equality observed |
| read_at.test | 10 | 0.001342s | 0.001459s | 0.001332s | byte equality observed |
| read_at_select.test | 10 | 0.001348s | 0.001486s | 0.001330s | byte equality observed |
| read_select.test | 10 | 0.001148s | 0.001187s | 0.001070s | byte equality observed |
| read_until.test | 10 | 0.000978s | 0.000978s | 0.000899s | byte equality observed |
| read_until_select.test | 10 | 0.000969s | 0.000978s | 0.000913s | byte equality observed |
| recycling_allocator.test | 10 | 0.000824s | 0.000818s | 0.000746s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000828s | 0.000817s | 0.000802s | byte equality observed |
| signal_set.test | 10 | 0.000848s | 0.000837s | 0.000830s | byte equality observed |
| signal_set_select.test | 10 | 0.000829s | 0.000847s | 0.000823s | byte equality observed |
| socket_base.test | 10 | 0.000907s | 0.000944s | 0.000932s | byte equality observed |
| socket_base_select.test | 10 | 0.000899s | 0.000891s | 0.000903s | byte equality observed |
| spawn.test | 10 | 0.000981s | 0.000976s | 0.000988s | byte equality observed |
| spawn_select.test | 10 | 0.000984s | 0.000969s | 0.000972s | byte equality observed |
| static_thread_pool.test | 10 | 0.000811s | 0.000795s | 0.000791s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000780s | 0.000772s | 0.000810s | byte equality observed |
| strand.test | 1 | 0.001827s | 0.001701s | 0.001817s | byte equality observed |
| strand_select.test | 1 | 0.001497s | 0.001490s | 0.001549s | byte equality observed |
| streambuf.test | 10 | 0.000870s | 0.000895s | 0.000898s | byte equality observed |
| streambuf_select.test | 10 | 0.000846s | 0.000870s | 0.000880s | byte equality observed |
| thread_pool.test | 10 | 0.001589s | 0.001590s | 0.001596s | byte equality observed |
| thread_pool_select.test | 10 | 0.001547s | 0.001586s | 0.001573s | byte equality observed |
| write.test | 10 | 0.001230s | 0.001213s | 0.001188s | byte equality observed |
| write_at.test | 10 | 0.001317s | 0.001300s | 0.001296s | byte equality observed |
| write_at_select.test | 10 | 0.001303s | 0.001318s | 0.001283s | byte equality observed |
| write_select.test | 10 | 0.001206s | 0.001146s | 0.001200s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
