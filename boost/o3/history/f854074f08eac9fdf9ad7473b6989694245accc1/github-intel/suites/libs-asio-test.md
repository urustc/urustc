# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.630044 | 3.479029 | 2.930297 | 0.001999 | 0.002126 | 0.001462 |
| any_completion_executor_select.test | RUN | 0.643186 | 3.502117 | 3.074817 | 0.001790 | 0.001845 | 0.001845 |
| any_completion_handler.test | RUN | 0.611352 | 3.197143 | 2.743629 | 0.001516 | 0.001374 | 0.001247 |
| any_completion_handler_select.test | RUN | 0.628456 | 3.274351 | 2.852868 | 0.001097 | 0.001455 | 0.001285 |
| any_io_executor.test | RUN | 0.665767 | 3.714985 | 3.255343 | 0.001900 | 0.001757 | 0.001765 |
| any_io_executor_select.test | RUN | 0.680630 | 3.702684 | 3.330824 | 0.001683 | 0.001962 | 0.001620 |
| append.test | RUN | 0.523272 | 2.975440 | 2.460911 | 0.001222 | 0.001546 | 0.001338 |
| append_select.test | RUN | 0.537153 | 3.078541 | 2.390126 | 0.001260 | 0.001509 | 0.001185 |
| as_tuple.test | RUN | 0.697466 | 3.601722 | 3.358727 | 0.001480 | 0.001366 | 0.001460 |
| as_tuple_select.test | RUN | 0.705966 | 3.570464 | 3.325112 | 0.001615 | 0.001524 | 0.001307 |
| associated_allocator.test | LINK | 0.134105 | 0.295844 | 0.352603 | — | — | — |
| associated_allocator_select.test | LINK | 0.134402 | 0.289366 | 0.352768 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.146315 | 0.314288 | 0.384957 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.145592 | 0.322564 | 0.386354 | — | — | — |
| associated_executor.test | LINK | 0.220169 | 0.556668 | 0.624095 | — | — | — |
| associated_executor_select.test | LINK | 0.213704 | 0.546387 | 0.627919 | — | — | — |
| associated_immediate_executor.test | LINK | 0.196158 | 0.505280 | 0.571715 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.200841 | 0.511159 | 0.571224 | — | — | — |
| associator.test | LINK | 0.105896 | 0.232208 | 0.289024 | — | — | — |
| associator_select.test | LINK | 0.103789 | 0.234113 | 0.289307 | — | — | — |
| awaitable.test | LINK | 0.105105 | 0.237086 | 0.286308 | — | — | — |
| awaitable_select.test | LINK | 0.112198 | 0.243500 | 0.288777 | — | — | — |
| basic_datagram_socket.test | LINK | 0.345483 | 0.767970 | 1.112416 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.348407 | 0.790753 | 1.125757 | — | — | — |
| basic_deadline_timer.test | LINK | 0.394906 | 0.895681 | 1.266779 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.404450 | 0.919694 | 1.286279 | — | — | — |
| basic_file.test | LINK | 0.106006 | 0.242663 | 0.294663 | — | — | — |
| basic_file_select.test | LINK | 0.106339 | 0.236845 | 0.294036 | — | — | — |
| basic_random_access_file.test | LINK | 0.105926 | 0.240327 | 0.297175 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.109643 | 0.240747 | 0.290815 | — | — | — |
| basic_raw_socket.test | LINK | 0.339925 | 0.781763 | 1.117767 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.345890 | 0.801753 | 1.143727 | — | — | — |
| basic_readable_pipe.test | LINK | 0.323192 | 0.741271 | 0.960251 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.341585 | 0.796372 | 1.169263 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.349023 | 0.777229 | 1.118504 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.356034 | 0.789463 | 1.150805 | — | — | — |
| basic_signal_set.test | LINK | 0.320421 | 0.715131 | 0.881688 | — | — | — |
| basic_signal_set_select.test | LINK | 0.335157 | 0.766069 | 1.097903 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.352761 | 0.769377 | 1.108225 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.359506 | 0.799466 | 1.147089 | — | — | — |
| basic_stream_file.test | LINK | 0.109198 | 0.244648 | 0.299601 | — | — | — |
| basic_stream_file_select.test | LINK | 0.107908 | 0.243580 | 0.293028 | — | — | — |
| basic_stream_socket.test | LINK | 0.349964 | 0.797181 | 1.110508 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.352967 | 0.798259 | 1.131124 | — | — | — |
| basic_streambuf.test | LINK | 0.167568 | 0.362222 | 0.424929 | — | — | — |
| basic_streambuf_select.test | LINK | 0.168751 | 0.355987 | 0.427640 | — | — | — |
| basic_waitable_timer.test | LINK | 0.328308 | 0.747849 | 1.038383 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.331872 | 0.759780 | 1.057001 | — | — | — |
| basic_writable_pipe.test | LINK | 0.333804 | 0.744681 | 0.961708 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.345400 | 0.807228 | 1.176069 | — | — | — |
| bind_allocator.test | RUN | 0.585650 | 3.031278 | 2.623009 | 0.002038 | 0.002044 | 0.001638 |
| bind_allocator_select.test | RUN | 0.592164 | 3.087749 | 2.592249 | 0.001562 | 0.001978 | 0.001094 |
| bind_cancellation_slot.test | RUN | 0.600771 | 3.099852 | 2.712612 | 0.001011 | 0.001053 | 0.000919 |
| bind_cancellation_slot_select.test | RUN | 0.612426 | 3.081930 | 2.578765 | 0.000963 | 0.001030 | 0.000906 |
| bind_executor.test | RUN | 0.396909 | 2.117603 | 1.663977 | 0.001808 | 0.001633 | 0.001634 |
| bind_executor_select.test | RUN | 0.409821 | 2.131295 | 1.658784 | 0.001608 | 0.001441 | 0.001456 |
| bind_immediate_executor.test | RUN | 0.295348 | 1.710621 | 1.061278 | 0.000946 | 0.000970 | 0.000881 |
| bind_immediate_executor_select.test | RUN | 0.303991 | 1.650859 | 1.145298 | 0.000937 | 0.000929 | 0.000836 |
| buffer.test | RUN | 0.189119 | 0.701353 | 0.619709 | 0.000939 | 0.000891 | 0.000904 |
| buffer_select.test | RUN | 0.191744 | 0.693883 | 0.613903 | 0.000957 | 0.000913 | 0.000860 |
| buffer_registration.test | LINK | 0.137110 | 0.346885 | 0.362948 | — | — | — |
| buffer_registration_select.test | LINK | 0.140107 | 0.342748 | 0.358438 | — | — | — |
| buffered_read_stream.test | RUN | 0.715314 | 4.576974 | 3.701151 | 0.001273 | 0.001718 | 0.001754 |
| buffered_read_stream_select.test | RUN | 0.718796 | 4.637686 | 3.767612 | 0.001350 | 0.001571 | 0.001579 |
| buffered_stream.test | RUN | 1.086150 | 7.311012 | 6.578158 | 0.001616 | 0.001693 | 0.001668 |
| buffered_stream_select.test | RUN | 1.114970 | 7.393314 | 6.413264 | 0.001639 | 0.001508 | 0.001655 |
| buffered_write_stream.test | RUN | 1.211614 | 6.373857 | 5.653618 | 0.001720 | 0.001745 | 0.001538 |
| buffered_write_stream_select.test | RUN | 1.208926 | 6.370621 | 5.444678 | 0.001668 | 0.001608 | 0.001570 |
| buffers_iterator.test | RUN | 0.293303 | 0.551013 | 0.894852 | 0.001467 | 0.001107 | 0.001194 |
| buffers_iterator_select.test | RUN | 0.291734 | 0.551426 | 0.886995 | 0.001269 | 0.001343 | 0.001105 |
| cancel_after.test | RUN | 0.942615 | 4.873778 | 4.079575 | 0.003470 | 0.003429 | 0.003582 |
| cancel_after_select.test | RUN | 0.929994 | 4.814006 | 4.064428 | 0.003580 | 0.002896 | 0.002914 |
| cancel_at.test | RUN | 0.862459 | 4.337670 | 4.103286 | 0.003417 | 0.002933 | 0.003051 |
| cancel_at_select.test | RUN | 0.857942 | 4.311579 | 4.063309 | 0.003050 | 0.002791 | 0.002584 |
| cancellation_signal.test | LINK | 0.101728 | 0.202431 | 0.237432 | — | — | — |
| cancellation_signal_select.test | LINK | 0.098361 | 0.202782 | 0.303885 | — | — | — |
| cancellation_state.test | LINK | 0.141262 | 0.203054 | 0.378700 | — | — | — |
| cancellation_state_select.test | LINK | 0.139278 | 0.203764 | 0.367745 | — | — | — |
| cancellation_type.test | LINK | 0.107915 | 0.158384 | 0.302738 | — | — | — |
| cancellation_type_select.test | LINK | 0.106812 | 0.159626 | 0.293042 | — | — | — |
| co_composed.test | RUN | 0.109250 | 0.160244 | 0.300118 | 0.001393 | 0.000932 | 0.001240 |
| co_composed_select.test | RUN | 0.108591 | 0.160110 | 0.295981 | 0.001202 | 0.001316 | 0.001208 |
| co_spawn.test | LINK | 0.105970 | 0.178796 | 0.280570 | — | — | — |
| co_spawn_select.test | LINK | 0.106067 | 0.233608 | 0.295644 | — | — | — |
| completion_condition.test | LINK | 0.142744 | 0.377345 | 0.393101 | — | — | — |
| completion_condition_select.test | LINK | 0.139650 | 0.377458 | 0.391801 | — | — | — |
| compose.test | RUN | 0.734322 | 3.756532 | 3.339644 | 0.002038 | 0.001762 | 0.001702 |
| compose_select.test | RUN | 0.750375 | 3.680657 | 3.339102 | 0.001969 | 0.001303 | 0.001298 |
| composed.test | RUN | 0.685063 | 3.697472 | 3.264803 | 0.001766 | 0.001467 | 0.001328 |
| composed_select.test | RUN | 0.703854 | 3.669842 | 3.257955 | 0.001474 | 0.001299 | 0.001381 |
| config.test | RUN | 0.349970 | 2.367497 | 1.373906 | 0.001608 | 0.001436 | 0.001239 |
| config_select.test | RUN | 0.392667 | 2.475107 | 1.609864 | 0.001521 | 0.001271 | 0.001180 |
| connect.test | LINK | 1.329718 | 7.938543 | 7.004400 | — | — | — |
| connect_select.test | LINK | 1.356371 | 7.932565 | 6.929971 | — | — | — |
| connect_pipe.test | RUN | 0.623089 | 3.038690 | 2.595515 | 0.001340 | 0.001542 | 0.001391 |
| connect_pipe_select.test | RUN | 0.643862 | 3.105134 | 2.737482 | 0.001565 | 0.001328 | 0.001255 |
| consign.test | RUN | 0.537171 | 2.921050 | 2.419904 | 0.001444 | 0.001275 | 0.001251 |
| consign_select.test | RUN | 0.532463 | 2.963089 | 2.344542 | 0.001334 | 0.001366 | 0.001213 |
| coroutine.test | LINK | 0.118053 | 0.278201 | 0.337318 | — | — | — |
| coroutine_select.test | LINK | 0.113889 | 0.282272 | 0.332672 | — | — | — |
| deadline_timer.test | RUN | 0.774684 | 3.839428 | 3.403228 | 0.002719 | 0.002994 | 0.003025 |
| deadline_timer_select.test | RUN | 0.797195 | 3.823275 | 3.400357 | 0.002302 | 0.002467 | 0.002317 |
| deferred.test | RUN | 0.119752 | 0.260856 | 0.321076 | 0.001209 | 0.001241 | 0.001140 |
| deferred_select.test | RUN | 0.122353 | 0.264254 | 0.315996 | 0.001339 | 0.001255 | 0.001005 |
| detached.test | LINK | 0.136861 | 0.287505 | 0.349639 | — | — | — |
| detached_select.test | LINK | 0.138915 | 0.289316 | 0.356711 | — | — | — |
| disposition.test | RUN | 0.198276 | 0.704519 | 0.657750 | 0.000972 | 0.001252 | 0.001417 |
| disposition_select.test | RUN | 0.173641 | 0.694286 | 0.670655 | 0.000961 | 0.001179 | 0.001309 |
| error.test | RUN | 0.122552 | 0.670691 | 0.611376 | 0.000953 | 0.001186 | 0.001260 |
| error_select.test | RUN | 0.122424 | 0.667596 | 0.593450 | 0.000917 | 0.001285 | 0.001295 |
| file_base.test | LINK | 0.151328 | 0.546879 | 0.643975 | — | — | — |
| file_base_select.test | LINK | 0.148606 | 0.541894 | 0.538805 | — | — | — |
| fwd_first.test | LINK | 0.351496 | 0.916049 | 1.157506 | — | — | — |
| fwd_last.test | LINK | 0.349328 | 0.837784 | 1.141727 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.132450 | 0.317774 | 0.413855 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.130051 | 0.311768 | 0.412298 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.583366 | 2.956004 | 2.435561 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.583368 | 3.055909 | 2.376787 | — | — | — |
| generic_raw_protocol.test | LINK | 0.585180 | 2.972692 | 2.421028 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.580487 | 3.041848 | 2.354189 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.504582 | 2.519657 | 2.036820 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.506421 | 2.515510 | 2.041890 | — | — | — |
| generic_stream_protocol.test | LINK | 0.532950 | 2.708839 | 2.172950 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.537650 | 2.737310 | 2.195158 | — | — | — |
| high_resolution_timer.test | LINK | 0.219360 | 0.473285 | 0.638306 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.222589 | 0.482169 | 0.651976 | — | — | — |
| immediate.test | LINK | 0.149110 | 0.365609 | 0.390486 | — | — | — |
| immediate_select.test | LINK | 0.150920 | 0.361510 | 0.390271 | — | — | — |
| inline_executor.test | RUN | 0.184630 | 0.571703 | 0.587816 | 0.000957 | 0.000921 | 0.000872 |
| inline_executor_select.test | RUN | 0.186008 | 0.571043 | 0.588229 | 0.000933 | 0.000885 | 0.000824 |
| inline_or_executor.test | RUN | 0.320910 | 1.751417 | 1.216029 | 0.000939 | 0.000934 | 0.000899 |
| inline_or_executor_select.test | RUN | 0.331806 | 1.768491 | 1.296439 | 0.000950 | 0.000920 | 0.000913 |
| io_context.test | RUN | 0.477576 | 2.688230 | 2.067621 | 0.001986 | 0.001821 | 0.001826 |
| io_context_select.test | RUN | 0.484725 | 2.600504 | 2.076243 | 0.001667 | 0.001688 | 0.001866 |
| io_context_strand.test | RUN | 0.436915 | 2.242180 | 1.865193 | 0.001852 | 0.001598 | 0.001819 |
| io_context_strand_select.test | RUN | 0.439118 | 2.218118 | 1.870166 | 0.001729 | 0.001527 | 0.001796 |
| ip_address.test | LINK | 0.156733 | 0.504729 | 0.613805 | — | — | — |
| ip_address_select.test | LINK | 0.157459 | 0.508754 | 0.552619 | — | — | — |
| ip_address_v4.test | LINK | 0.158117 | 0.534466 | 0.921468 | — | — | — |
| ip_address_v4_select.test | LINK | 0.155906 | 0.533865 | 0.894528 | — | — | — |
| ip_address_v6.test | LINK | 0.204994 | 0.702328 | 1.110439 | — | — | — |
| ip_address_v6_select.test | LINK | 0.201033 | 0.702510 | 1.105282 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.133817 | 0.332023 | 0.722347 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.137311 | 0.333362 | 0.711135 | — | — | — |
| ip_basic_resolver.test | LINK | 0.228089 | 0.512911 | 1.084100 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.233875 | 0.623206 | 1.094482 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.075259 | 0.244666 | 0.303655 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.084318 | 0.235968 | 0.294983 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.136442 | 0.498047 | 0.692950 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.136549 | 0.477386 | 0.686377 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.131745 | 0.469465 | 0.663644 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.130461 | 0.480832 | 0.657827 | — | — | — |
| ip_host_name.test | RUN | 0.144936 | 0.648589 | 0.757211 | 0.001009 | 0.001244 | 0.001318 |
| ip_host_name_select.test | RUN | 0.142787 | 0.642733 | 0.753460 | 0.000979 | 0.001223 | 0.001230 |
| ip_icmp.test | RUN | 0.737001 | 6.328405 | 5.189282 | 0.000963 | 0.001236 | 0.001447 |
| ip_icmp_select.test | RUN | 0.734684 | 6.482919 | 4.990221 | 0.000931 | 0.001245 | 0.001295 |
| ip_multicast.test | RUN | 0.411575 | 3.108595 | 2.818716 | 0.001111 | 0.001394 | 0.001589 |
| ip_multicast_select.test | RUN | 0.417358 | 3.096935 | 2.834491 | 0.001036 | 0.001164 | 0.001522 |
| ip_resolver_query_base.test | LINK | 0.086248 | 0.259201 | 0.324885 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.085166 | 0.259277 | 0.310840 | — | — | — |
| ip_tcp.test | RUN | 1.071579 | 9.339708 | 7.974708 | 0.001309 | 0.001814 | 0.001850 |
| ip_tcp_select.test | RUN | 1.079346 | 9.640818 | 7.673909 | 0.001243 | 0.001769 | 0.002015 |
| ip_udp.test | RUN | 0.762282 | 6.719813 | 5.365403 | 0.001110 | 0.001342 | 0.001685 |
| ip_udp_select.test | RUN | 0.760804 | 6.818568 | 5.330686 | 0.001032 | 0.001390 | 0.001652 |
| ip_unicast.test | RUN | 0.369008 | 2.856161 | 2.484412 | 0.000994 | 0.001529 | 0.001664 |
| ip_unicast_select.test | RUN | 0.371106 | 2.901585 | 2.509057 | 0.001033 | 0.001358 | 0.001393 |
| ip_v6_only.test | RUN | 0.378139 | 2.956142 | 2.645190 | 0.001025 | 0.001535 | 0.001321 |
| ip_v6_only_select.test | RUN | 0.386381 | 3.028004 | 2.583247 | 0.000962 | 0.001402 | 0.001393 |
| is_read_buffered.test | RUN | 0.257867 | 0.877453 | 1.339990 | 0.000950 | 0.001265 | 0.001055 |
| is_read_buffered_select.test | RUN | 0.262333 | 0.892484 | 1.381694 | 0.000935 | 0.001184 | 0.001298 |
| is_write_buffered.test | RUN | 0.257853 | 0.876736 | 1.306095 | 0.000941 | 0.001393 | 0.001431 |
| is_write_buffered_select.test | RUN | 0.262717 | 0.888487 | 1.323543 | 0.000976 | 0.001245 | 0.001442 |
| local_basic_endpoint.test | LINK | 0.127063 | 0.482712 | 0.674658 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.126780 | 0.482867 | 0.675597 | — | — | — |
| local_connect_pair.test | LINK | 0.350764 | 2.897695 | 2.440281 | — | — | — |
| local_connect_pair_select.test | LINK | 0.354960 | 2.906590 | 2.429143 | — | — | — |
| local_datagram_protocol.test | LINK | 0.484237 | 3.751442 | 3.454592 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.487701 | 3.740490 | 3.351923 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.500725 | 3.714682 | 3.343495 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.499979 | 3.799525 | 3.352527 | — | — | — |
| local_stream_protocol.test | LINK | 0.460634 | 3.499528 | 3.147091 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.463318 | 3.542935 | 3.141020 | — | — | — |
| placeholders.test | LINK | 0.081252 | 0.252767 | 0.331921 | — | — | — |
| placeholders_select.test | LINK | 0.080707 | 0.252304 | 0.332488 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.224894 | 0.718677 | 0.972945 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.229602 | 0.765471 | 1.189135 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.225211 | 0.734760 | 0.958389 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.231308 | 0.772647 | 1.178231 | — | — | — |
| posix_descriptor_base.test | LINK | 0.088485 | 0.270921 | 0.322096 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.087608 | 0.264239 | 0.324737 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.567979 | 3.603096 | 3.110696 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.618407 | 3.681932 | 3.098806 | — | — | — |
| prepend.test | RUN | 0.520509 | 2.887293 | 2.429753 | 0.001505 | 0.001270 | 0.001210 |
| prepend_select.test | RUN | 0.534814 | 2.964689 | 2.367662 | 0.001234 | 0.001406 | 0.001320 |
| random_access_file.test | LINK | 0.308340 | 0.641727 | 0.792345 | — | — | — |
| random_access_file_select.test | LINK | 0.315136 | 0.695089 | 0.976127 | — | — | — |
| read.test | RUN | 2.864029 | 18.571053 | 13.988364 | 0.001686 | 0.001760 | 0.001734 |
| read_select.test | RUN | 2.872007 | 18.186304 | 14.054825 | 0.001976 | 0.001852 | 0.001727 |
| read_at.test | RUN | 2.780278 | 23.642423 | 18.890930 | 0.002017 | 0.002331 | 0.002351 |
| read_at_select.test | RUN | 2.774460 | 23.821656 | 18.838209 | 0.002318 | 0.002334 | 0.002018 |
| read_until.test | RUN | 1.230050 | 7.062950 | 5.219803 | 0.001754 | 0.001384 | 0.001502 |
| read_until_select.test | RUN | 1.241942 | 7.218774 | 5.371186 | 0.001556 | 0.001374 | 0.001395 |
| readable_pipe.test | LINK | 0.555835 | 2.933380 | 2.449352 | — | — | — |
| readable_pipe_select.test | LINK | 0.574799 | 3.103875 | 2.583987 | — | — | — |
| recycling_allocator.test | RUN | 0.162855 | 0.416759 | 0.482132 | 0.001199 | 0.001292 | 0.001222 |
| recycling_allocator_select.test | RUN | 0.167262 | 0.410316 | 0.485486 | 0.001238 | 0.001334 | 0.001181 |
| redirect_disposition.test | LINK | 0.751036 | 4.160646 | 3.707615 | — | — | — |
| redirect_disposition_select.test | LINK | 0.764427 | 4.069374 | 3.729087 | — | — | — |
| redirect_error.test | LINK | 0.671052 | 3.435447 | 3.269611 | — | — | — |
| redirect_error_select.test | LINK | 0.684879 | 3.390941 | 3.237693 | — | — | — |
| registered_buffer.test | LINK | 0.159293 | 0.332002 | 0.455206 | — | — | — |
| registered_buffer_select.test | LINK | 0.158921 | 0.335138 | 0.434362 | — | — | — |
| signal_set.test | RUN | 0.541008 | 2.881170 | 2.305542 | 0.001281 | 0.001426 | 0.001351 |
| signal_set_select.test | RUN | 0.568681 | 2.962148 | 2.497535 | 0.001469 | 0.001288 | 0.001290 |
| signal_set_base.test | LINK | 0.123536 | 0.258561 | 0.313970 | — | — | — |
| signal_set_base_select.test | LINK | 0.126993 | 0.260070 | 0.317853 | — | — | — |
| socket_base.test | RUN | 0.708724 | 4.139952 | 3.469415 | 0.001598 | 0.001362 | 0.001338 |
| socket_base_select.test | RUN | 0.723920 | 4.075830 | 3.463630 | 0.001624 | 0.001282 | 0.001444 |
| spawn.test | RUN | 1.182253 | 6.876391 | 6.046532 | 0.001614 | 0.001374 | 0.001503 |
| spawn_select.test | RUN | 1.180989 | 6.954210 | 5.981788 | 0.001632 | 0.001627 | 0.001509 |
| static_thread_pool.test | RUN | 0.290427 | 0.634660 | 0.778388 | 0.001230 | 0.001069 | 0.001387 |
| static_thread_pool_select.test | RUN | 0.302396 | 0.688689 | 1.013771 | 0.001292 | 0.001324 | 0.001346 |
| steady_timer.test | LINK | 0.331901 | 0.714727 | 1.107619 | — | — | — |
| steady_timer_select.test | LINK | 0.333453 | 0.737282 | 1.117097 | — | — | — |
| strand.test | RUN | 0.751725 | 3.872993 | 3.501514 | 0.002272 | 0.001884 | 0.002133 |
| strand_select.test | RUN | 0.767355 | 3.865569 | 3.485919 | 0.001618 | 0.002057 | 0.002105 |
| stream_file.test | LINK | 0.303523 | 0.641519 | 0.794533 | — | — | — |
| stream_file_select.test | LINK | 0.327817 | 0.544230 | 1.002698 | — | — | — |
| streambuf.test | RUN | 0.194457 | 0.366513 | 0.578441 | 0.001416 | 0.000899 | 0.001184 |
| streambuf_select.test | RUN | 0.174245 | 0.364781 | 0.504988 | 0.000947 | 0.000889 | 0.000910 |
| system_timer.test | LINK | 0.470818 | 2.503697 | 2.299574 | — | — | — |
| system_timer_select.test | LINK | 0.473977 | 2.441527 | 2.049058 | — | — | — |
| system_context.test | LINK | 0.201050 | 0.420602 | 0.473511 | — | — | — |
| system_context_select.test | LINK | 0.205947 | 0.454360 | 0.598741 | — | — | — |
| system_executor.test | LINK | 0.272782 | 1.475631 | 0.998975 | — | — | — |
| system_executor_select.test | LINK | 0.276644 | 1.377488 | 1.095365 | — | — | — |
| this_coro.test | LINK | 0.074519 | 0.158663 | 0.192185 | — | — | — |
| this_coro_select.test | LINK | 0.077884 | 0.159352 | 0.192140 | — | — | — |
| thread_pool.test | RUN | 0.329793 | 1.824909 | 1.313160 | 0.001974 | 0.001651 | 0.001702 |
| thread_pool_select.test | RUN | 0.338024 | 1.861980 | 1.402991 | 0.001764 | 0.001618 | 0.001747 |
| time_traits.test | LINK | 0.172310 | 0.328802 | 0.393539 | — | — | — |
| time_traits_select.test | LINK | 0.168098 | 0.442875 | 0.393519 | — | — | — |
| ts_buffer.test | LINK | 0.164277 | 0.548884 | 0.423920 | — | — | — |
| ts_buffer_select.test | LINK | 0.163991 | 0.562865 | 0.415461 | — | — | — |
| ts_executor.test | LINK | 0.234008 | 0.792242 | 0.659466 | — | — | — |
| ts_executor_select.test | LINK | 0.242884 | 0.839509 | 0.870511 | — | — | — |
| ts_internet.test | LINK | 0.257445 | 0.852912 | 0.940614 | — | — | — |
| ts_internet_select.test | LINK | 0.259201 | 0.881944 | 1.187698 | — | — | — |
| ts_io_context.test | LINK | 0.208232 | 0.662339 | 0.791385 | — | — | — |
| ts_io_context_select.test | LINK | 0.213006 | 0.705914 | 0.999645 | — | — | — |
| ts_net.test | LINK | 0.302540 | 1.031275 | 1.621824 | — | — | — |
| ts_net_select.test | LINK | 0.306333 | 1.055427 | 1.603401 | — | — | — |
| ts_netfwd.test | LINK | 0.301834 | 1.014076 | 1.577428 | — | — | — |
| ts_netfwd_select.test | LINK | 0.317287 | 1.050335 | 1.640422 | — | — | — |
| ts_socket.test | LINK | 0.259398 | 0.807793 | 1.204728 | — | — | — |
| ts_socket_select.test | LINK | 0.259605 | 0.823190 | 1.216497 | — | — | — |
| ts_timer.test | LINK | 0.220199 | 0.715405 | 1.041474 | — | — | — |
| ts_timer_select.test | LINK | 0.227557 | 0.733457 | 1.074967 | — | — | — |
| use_awaitable.test | LINK | 0.074304 | 0.233963 | 0.293181 | — | — | — |
| use_awaitable_select.test | LINK | 0.073984 | 0.241346 | 0.290155 | — | — | — |
| wait_traits.test | LINK | 0.074757 | 0.236377 | 0.286884 | — | — | — |
| wait_traits_select.test | LINK | 0.076728 | 0.240910 | 0.295462 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.077195 | 0.238606 | 0.293352 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.073866 | 0.239392 | 0.289973 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.073440 | 0.237353 | 0.296250 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.074939 | 0.236005 | 0.293656 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.073660 | 0.234802 | 0.289357 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.074658 | 0.236249 | 0.286926 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.073842 | 0.241216 | 0.293193 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.075398 | 0.237603 | 0.293594 | — | — | — |
| windows_object_handle.test | LINK | 0.213130 | 0.660531 | 0.782105 | — | — | — |
| windows_object_handle_select.test | LINK | 0.218403 | 0.699744 | 0.997383 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.216416 | 0.708070 | 0.859781 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.224551 | 0.729804 | 1.069705 | — | — | — |
| windows_random_access_handle.test | LINK | 0.206049 | 0.662898 | 0.779784 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.217913 | 0.703045 | 0.977825 | — | — | — |
| windows_stream_handle.test | LINK | 0.208004 | 0.655131 | 0.782755 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.215127 | 0.699990 | 0.985388 | — | — | — |
| writable_pipe.test | LINK | 0.463576 | 2.969157 | 2.494827 | — | — | — |
| writable_pipe_select.test | LINK | 0.597103 | 3.069851 | 2.624921 | — | — | — |
| write.test | RUN | 2.748328 | 15.410041 | 13.866409 | 0.002025 | 0.001788 | 0.001678 |
| write_select.test | RUN | 2.757373 | 15.245261 | 14.002919 | 0.002028 | 0.001722 | 0.001811 |
| write_at.test | RUN | 2.700579 | 20.849942 | 17.264612 | 0.002452 | 0.002244 | 0.001834 |
| write_at_select.test | RUN | 2.732640 | 20.575311 | 17.464612 | 0.002244 | 0.002082 | 0.001744 |
| any_executor.test | RUN | 0.937494 | 6.836608 | 5.847558 | 0.001808 | 0.002154 | 0.001875 |
| blocking.test | RUN | 1.620677 | 9.178945 | 11.516879 | 0.003349 | 0.003445 | 0.002815 |
| blocking_adaptation.test | RUN | 0.804261 | 3.792733 | 5.182278 | 0.002222 | 0.002205 | 0.002028 |
| context_as.test | RUN | 0.471936 | 2.643526 | 1.719843 | 0.001411 | 0.001610 | 0.001317 |
| executor.test | RUN | 0.117646 | 0.253623 | 0.300437 | 0.001244 | 0.001633 | 0.001068 |
| inline_exception_handling.test | RUN | 1.593138 | 8.409228 | 11.199745 | 0.003052 | 0.002334 | 0.002320 |
| invocable_archetype.test | RUN | 0.109736 | 0.253196 | 0.281599 | 0.001348 | 0.001348 | 0.001097 |
| mapping.test | RUN | 1.480322 | 8.296534 | 11.328790 | 0.003302 | 0.002358 | 0.002306 |
| outstanding_work.test | RUN | 0.735562 | 3.695235 | 4.973377 | 0.002064 | 0.002060 | 0.001890 |
| prefer_only.test | RUN | 0.257962 | 1.458197 | 1.089877 | 0.001420 | 0.001443 | 0.001165 |
| relationship.test | RUN | 0.676548 | 3.468361 | 4.215932 | 0.001464 | 0.002068 | 0.001442 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.984× | 0.978×, 0.990× | 1.007× |
| clang | 0.993× | 1.009×, 0.978× | 1.013× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001241s | 0.001210s | 0.001203s | byte equality observed |
| any_completion_executor_select.test | 5 | 0.001227s | 0.001221s | 0.001204s | byte equality observed |
| any_completion_handler.test | 10 | 0.001006s | 0.001011s | 0.000999s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001010s | 0.000998s | 0.001005s | byte equality observed |
| any_io_executor.test | 5 | 0.001204s | 0.001194s | 0.001229s | byte equality observed |
| any_io_executor_select.test | 6 | 0.001217s | 0.001184s | 0.001191s | byte equality observed |
| append.test | 10 | 0.000968s | 0.000963s | 0.000961s | byte equality observed |
| append_select.test | 10 | 0.000954s | 0.000945s | 0.000946s | byte equality observed |
| as_tuple.test | 10 | 0.001028s | 0.001028s | 0.001020s | byte equality observed |
| as_tuple_select.test | 10 | 0.000959s | 0.000966s | 0.000944s | byte equality observed |
| bind_allocator.test | 1 | 0.001381s | 0.001335s | 0.001352s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001174s | 0.001127s | 0.001112s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000824s | 0.000832s | 0.000816s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000785s | 0.000791s | 0.000779s | byte equality observed |
| bind_executor.test | 1 | 0.001321s | 0.001299s | 0.001360s | byte equality observed |
| bind_executor_select.test | 1 | 0.001368s | 0.001262s | 0.001501s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000894s | 0.000918s | 0.000868s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000855s | 0.000879s | 0.000873s | byte equality observed |
| buffer.test | 10 | 0.000831s | 0.000827s | 0.000842s | byte equality observed |
| buffer_select.test | 10 | 0.000820s | 0.000833s | 0.000805s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001027s | 0.001027s | 0.001025s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.000984s | 0.000994s | 0.000967s | byte equality observed |
| buffered_stream.test | 10 | 0.001000s | 0.001010s | 0.000991s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000984s | 0.000989s | 0.000978s | byte equality observed |
| buffered_write_stream.test | 10 | 0.000991s | 0.001008s | 0.001006s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000992s | 0.000973s | 0.000985s | byte equality observed |
| buffers_iterator.test | 10 | 0.000814s | 0.000823s | 0.000821s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000762s | 0.000764s | 0.000728s | byte equality observed |
| cancel_after.test | 1 | 0.002477s | 0.002229s | 0.002848s | byte equality observed |
| cancel_after_select.test | 1 | 0.002186s | 0.002093s | 0.002403s | byte equality observed |
| cancel_at.test | 1 | 0.002647s | 0.002502s | 0.002999s | byte equality observed |
| cancel_at_select.test | 1 | 0.002596s | 0.002260s | 0.002890s | byte equality observed |
| co_composed.test | 10 | 0.000833s | 0.000845s | 0.000795s | byte equality observed |
| co_composed_select.test | 10 | 0.000763s | 0.000770s | 0.000755s | byte equality observed |
| compose.test | 1 | 0.001305s | 0.001222s | 0.001419s | byte equality observed |
| compose_select.test | 1 | 0.001119s | 0.001041s | 0.001162s | byte equality observed |
| composed.test | 1 | 0.001448s | 0.001203s | 0.001611s | byte equality observed |
| composed_select.test | 1 | 0.001264s | 0.001077s | 0.001286s | byte equality observed |
| config.test | 10 | 0.000889s | 0.000821s | 0.000868s | byte equality observed |
| config_select.test | 10 | 0.000845s | 0.000839s | 0.000858s | byte equality observed |
| connect_pipe.test | 10 | 0.000864s | 0.000894s | 0.000867s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000860s | 0.000904s | 0.000851s | byte equality observed |
| consign.test | 10 | 0.000855s | 0.000859s | 0.000876s | byte equality observed |
| consign_select.test | 10 | 0.000804s | 0.000828s | 0.000802s | byte equality observed |
| deadline_timer.test | 1 | 0.002080s | 0.002069s | 0.002058s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001851s | 0.001819s | 0.001768s | byte equality observed |
| deferred.test | 10 | 0.000783s | 0.000757s | 0.000826s | byte equality observed |
| deferred_select.test | 10 | 0.000742s | 0.000730s | 0.000749s | byte equality observed |
| disposition.test | 10 | 0.000791s | 0.000764s | 0.000788s | byte equality observed |
| disposition_select.test | 10 | 0.000783s | 0.000770s | 0.000782s | byte equality observed |
| error.test | 10 | 0.000762s | 0.000763s | 0.000766s | byte equality observed |
| error_select.test | 10 | 0.000757s | 0.000764s | 0.000762s | byte equality observed |
| inline_executor.test | 10 | 0.000767s | 0.000770s | 0.000760s | byte equality observed |
| inline_executor_select.test | 10 | 0.000768s | 0.000761s | 0.000767s | byte equality observed |
| inline_or_executor.test | 10 | 0.000771s | 0.000777s | 0.000752s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000772s | 0.000784s | 0.000771s | byte equality observed |
| io_context.test | 1 | 0.001732s | 0.001634s | 0.001788s | byte equality observed |
| io_context_select.test | 1 | 0.001684s | 0.001610s | 0.001961s | byte equality observed |
| io_context_strand.test | 1 | 0.001961s | 0.001930s | 0.002009s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001533s | 0.001582s | 0.001694s | byte equality observed |
| ip_host_name.test | 10 | 0.000837s | 0.000835s | 0.000835s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000762s | 0.000755s | 0.000757s | byte equality observed |
| ip_icmp.test | 10 | 0.000770s | 0.000778s | 0.000754s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000772s | 0.000782s | 0.000755s | byte equality observed |
| ip_multicast.test | 10 | 0.000841s | 0.000845s | 0.000831s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000821s | 0.000820s | 0.000813s | byte equality observed |
| ip_tcp.test | 10 | 0.001047s | 0.001046s | 0.001043s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001008s | 0.001000s | 0.000997s | byte equality observed |
| ip_udp.test | 10 | 0.000855s | 0.000852s | 0.000845s | byte equality observed |
| ip_udp_select.test | 10 | 0.000850s | 0.000837s | 0.000832s | byte equality observed |
| ip_unicast.test | 10 | 0.000810s | 0.000803s | 0.000805s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000800s | 0.000794s | 0.000790s | byte equality observed |
| ip_v6_only.test | 10 | 0.000804s | 0.000799s | 0.000794s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000794s | 0.000796s | 0.000795s | byte equality observed |
| is_read_buffered.test | 10 | 0.000747s | 0.000728s | 0.000755s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000740s | 0.000739s | 0.000741s | byte equality observed |
| is_write_buffered.test | 10 | 0.000728s | 0.000744s | 0.000736s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000741s | 0.000737s | 0.000741s | byte equality observed |
| prepend.test | 10 | 0.000794s | 0.000798s | 0.000790s | byte equality observed |
| prepend_select.test | 10 | 0.000782s | 0.000821s | 0.000777s | byte equality observed |
| read.test | 10 | 0.001127s | 0.001118s | 0.001065s | byte equality observed |
| read_at.test | 10 | 0.001332s | 0.001420s | 0.001300s | byte equality observed |
| read_at_select.test | 10 | 0.001335s | 0.001463s | 0.001303s | byte equality observed |
| read_select.test | 10 | 0.001176s | 0.001145s | 0.001055s | byte equality observed |
| read_until.test | 10 | 0.000966s | 0.000940s | 0.000867s | byte equality observed |
| read_until_select.test | 10 | 0.000968s | 0.000930s | 0.000869s | byte equality observed |
| recycling_allocator.test | 10 | 0.000812s | 0.000811s | 0.000780s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000824s | 0.000812s | 0.000792s | byte equality observed |
| signal_set.test | 10 | 0.000810s | 0.000822s | 0.000837s | byte equality observed |
| signal_set_select.test | 10 | 0.000835s | 0.000813s | 0.000831s | byte equality observed |
| socket_base.test | 10 | 0.000900s | 0.000878s | 0.000900s | byte equality observed |
| socket_base_select.test | 10 | 0.000911s | 0.000922s | 0.000873s | byte equality observed |
| spawn.test | 10 | 0.000965s | 0.000940s | 0.000959s | byte equality observed |
| spawn_select.test | 10 | 0.000985s | 0.000945s | 0.000981s | byte equality observed |
| static_thread_pool.test | 10 | 0.000828s | 0.000806s | 0.000785s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000756s | 0.000754s | 0.000779s | byte equality observed |
| strand.test | 1 | 0.001635s | 0.001575s | 0.001654s | byte equality observed |
| strand_select.test | 1 | 0.001396s | 0.001362s | 0.001428s | byte equality observed |
| streambuf.test | 10 | 0.000872s | 0.000840s | 0.000883s | byte equality observed |
| streambuf_select.test | 10 | 0.000837s | 0.000837s | 0.000837s | byte equality observed |
| thread_pool.test | 10 | 0.001576s | 0.001535s | 0.001542s | byte equality observed |
| thread_pool_select.test | 10 | 0.001507s | 0.001518s | 0.001543s | byte equality observed |
| write.test | 10 | 0.001246s | 0.001178s | 0.001168s | byte equality observed |
| write_at.test | 10 | 0.001345s | 0.001294s | 0.001295s | byte equality observed |
| write_at_select.test | 10 | 0.001309s | 0.001306s | 0.001286s | byte equality observed |
| write_select.test | 10 | 0.001202s | 0.001139s | 0.001165s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
