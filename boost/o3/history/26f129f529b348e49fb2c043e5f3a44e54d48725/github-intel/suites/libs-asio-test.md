# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.536943 | 3.472157 | 2.964770 | 0.002016 | 0.001950 | 0.001918 |
| any_completion_executor_select.test | RUN | 0.543398 | 3.515135 | 3.109083 | 0.001835 | 0.001836 | 0.001688 |
| any_completion_handler.test | RUN | 0.615209 | 3.211917 | 2.750088 | 0.001454 | 0.001365 | 0.001498 |
| any_completion_handler_select.test | RUN | 0.616234 | 3.321884 | 2.932117 | 0.001080 | 0.001516 | 0.001334 |
| any_io_executor.test | RUN | 0.559288 | 3.768448 | 3.229655 | 0.001708 | 0.002024 | 0.002003 |
| any_io_executor_select.test | RUN | 0.575301 | 3.662379 | 3.394510 | 0.001728 | 0.002088 | 0.001622 |
| append.test | RUN | 0.523545 | 2.982316 | 2.422166 | 0.001381 | 0.001591 | 0.001337 |
| append_select.test | RUN | 0.530858 | 3.106047 | 2.429238 | 0.001356 | 0.001584 | 0.001262 |
| as_tuple.test | RUN | 0.680068 | 3.705169 | 3.424222 | 0.001613 | 0.001490 | 0.001405 |
| as_tuple_select.test | RUN | 0.689958 | 3.610025 | 3.352339 | 0.001486 | 0.001319 | 0.001273 |
| associated_allocator.test | LINK | 0.136091 | 0.301243 | 0.359725 | — | — | — |
| associated_allocator_select.test | LINK | 0.135612 | 0.293053 | 0.360910 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.147350 | 0.318425 | 0.395798 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.147217 | 0.320903 | 0.391818 | — | — | — |
| associated_executor.test | LINK | 0.218401 | 0.559299 | 0.679769 | — | — | — |
| associated_executor_select.test | LINK | 0.213142 | 0.553425 | 0.672568 | — | — | — |
| associated_immediate_executor.test | LINK | 0.194827 | 0.512085 | 0.588068 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.200286 | 0.520879 | 0.585715 | — | — | — |
| associator.test | LINK | 0.109957 | 0.243122 | 0.297026 | — | — | — |
| associator_select.test | LINK | 0.106753 | 0.242605 | 0.296220 | — | — | — |
| awaitable.test | LINK | 0.106984 | 0.241672 | 0.296631 | — | — | — |
| awaitable_select.test | LINK | 0.110908 | 0.244567 | 0.297750 | — | — | — |
| basic_datagram_socket.test | LINK | 0.338672 | 0.776739 | 1.099944 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.341092 | 0.797268 | 1.140167 | — | — | — |
| basic_deadline_timer.test | LINK | 0.401557 | 0.927817 | 1.262755 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.408736 | 0.943433 | 1.296423 | — | — | — |
| basic_file.test | LINK | 0.109930 | 0.250130 | 0.294626 | — | — | — |
| basic_file_select.test | LINK | 0.109311 | 0.245778 | 0.294135 | — | — | — |
| basic_random_access_file.test | LINK | 0.108402 | 0.248627 | 0.293173 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.109925 | 0.243398 | 0.296621 | — | — | — |
| basic_raw_socket.test | LINK | 0.343289 | 0.789909 | 1.128276 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.346363 | 0.802149 | 1.136893 | — | — | — |
| basic_readable_pipe.test | LINK | 0.327417 | 0.747246 | 0.967795 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.343289 | 0.804922 | 1.186286 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.345589 | 0.779098 | 1.129076 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.352207 | 0.804020 | 1.134590 | — | — | — |
| basic_signal_set.test | LINK | 0.320371 | 0.726627 | 0.880165 | — | — | — |
| basic_signal_set_select.test | LINK | 0.326643 | 0.786095 | 1.090337 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.343395 | 0.775043 | 1.108300 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.349640 | 0.808512 | 1.125697 | — | — | — |
| basic_stream_file.test | LINK | 0.108599 | 0.249914 | 0.296510 | — | — | — |
| basic_stream_file_select.test | LINK | 0.111319 | 0.248506 | 0.300730 | — | — | — |
| basic_stream_socket.test | LINK | 0.343214 | 0.777262 | 1.125461 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.348567 | 0.803395 | 1.153746 | — | — | — |
| basic_streambuf.test | LINK | 0.164313 | 0.358074 | 0.436777 | — | — | — |
| basic_streambuf_select.test | LINK | 0.165345 | 0.360082 | 0.434320 | — | — | — |
| basic_waitable_timer.test | LINK | 0.320513 | 0.738037 | 1.061994 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.323878 | 0.748150 | 1.073352 | — | — | — |
| basic_writable_pipe.test | LINK | 0.323741 | 0.756220 | 0.972944 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.340976 | 0.794197 | 1.193208 | — | — | — |
| bind_allocator.test | RUN | 0.567410 | 3.035534 | 2.684448 | 0.001948 | 0.001817 | 0.001936 |
| bind_allocator_select.test | RUN | 0.577131 | 3.097745 | 2.709397 | 0.001129 | 0.001705 | 0.001488 |
| bind_cancellation_slot.test | RUN | 0.575252 | 3.070464 | 2.712650 | 0.001201 | 0.001123 | 0.001022 |
| bind_cancellation_slot_select.test | RUN | 0.593912 | 3.063181 | 2.612343 | 0.001016 | 0.001074 | 0.000959 |
| bind_executor.test | RUN | 0.389056 | 2.115215 | 1.692775 | 0.001734 | 0.001657 | 0.001714 |
| bind_executor_select.test | RUN | 0.399225 | 2.117167 | 1.703622 | 0.001563 | 0.001529 | 0.001475 |
| bind_immediate_executor.test | RUN | 0.287550 | 1.707249 | 1.081590 | 0.000926 | 0.000943 | 0.000914 |
| bind_immediate_executor_select.test | RUN | 0.298748 | 1.681585 | 1.166936 | 0.000958 | 0.000954 | 0.000893 |
| buffer.test | RUN | 0.172290 | 0.698355 | 0.635779 | 0.000990 | 0.000934 | 0.000940 |
| buffer_select.test | RUN | 0.174043 | 0.705044 | 0.623231 | 0.000941 | 0.000971 | 0.000820 |
| buffer_registration.test | LINK | 0.137738 | 0.351646 | 0.365849 | — | — | — |
| buffer_registration_select.test | LINK | 0.137941 | 0.347425 | 0.361810 | — | — | — |
| buffered_read_stream.test | RUN | 0.655927 | 4.619324 | 3.631444 | 0.001263 | 0.001806 | 0.001602 |
| buffered_read_stream_select.test | RUN | 0.659349 | 4.686542 | 3.852018 | 0.001089 | 0.001804 | 0.001574 |
| buffered_stream.test | RUN | 0.924988 | 7.331690 | 6.891486 | 0.001798 | 0.001724 | 0.001894 |
| buffered_stream_select.test | RUN | 0.937846 | 7.317710 | 6.542751 | 0.001774 | 0.001673 | 0.001776 |
| buffered_write_stream.test | RUN | 1.108881 | 6.457352 | 5.817535 | 0.001884 | 0.001739 | 0.001490 |
| buffered_write_stream_select.test | RUN | 1.115374 | 6.503133 | 5.697407 | 0.001740 | 0.001710 | 0.001558 |
| buffers_iterator.test | RUN | 0.314435 | 0.555586 | 0.911569 | 0.001301 | 0.001369 | 0.001179 |
| buffers_iterator_select.test | RUN | 0.313010 | 0.567467 | 0.893736 | 0.001268 | 0.001329 | 0.001226 |
| cancel_after.test | RUN | 0.918518 | 5.026328 | 4.185728 | 0.003662 | 0.003556 | 0.003787 |
| cancel_after_select.test | RUN | 0.932117 | 4.934542 | 4.096461 | 0.003159 | 0.003074 | 0.003063 |
| cancel_at.test | RUN | 0.808144 | 4.458377 | 4.089149 | 0.003106 | 0.003064 | 0.003407 |
| cancel_at_select.test | RUN | 0.803157 | 4.337348 | 4.089985 | 0.003006 | 0.003082 | 0.003192 |
| cancellation_signal.test | LINK | 0.096126 | 0.202236 | 0.303595 | — | — | — |
| cancellation_signal_select.test | LINK | 0.095322 | 0.198975 | 0.320351 | — | — | — |
| cancellation_state.test | LINK | 0.135805 | 0.202914 | 0.376480 | — | — | — |
| cancellation_state_select.test | LINK | 0.140304 | 0.198438 | 0.376442 | — | — | — |
| cancellation_type.test | LINK | 0.099287 | 0.158668 | 0.297921 | — | — | — |
| cancellation_type_select.test | LINK | 0.109151 | 0.157340 | 0.293226 | — | — | — |
| co_composed.test | RUN | 0.108885 | 0.159159 | 0.295059 | 0.001177 | 0.000878 | 0.001451 |
| co_composed_select.test | RUN | 0.108095 | 0.158341 | 0.300343 | 0.001148 | 0.000986 | 0.001608 |
| co_spawn.test | LINK | 0.107549 | 0.239809 | 0.297673 | — | — | — |
| co_spawn_select.test | LINK | 0.112445 | 0.199359 | 0.292741 | — | — | — |
| completion_condition.test | LINK | 0.140975 | 0.377297 | 0.393355 | — | — | — |
| completion_condition_select.test | LINK | 0.141800 | 0.365223 | 0.412509 | — | — | — |
| compose.test | RUN | 0.691971 | 3.771585 | 3.372466 | 0.001964 | 0.001639 | 0.001836 |
| compose_select.test | RUN | 0.703635 | 3.714896 | 3.425331 | 0.001472 | 0.001977 | 0.001760 |
| composed.test | RUN | 0.671681 | 3.774609 | 3.322081 | 0.001532 | 0.001443 | 0.001504 |
| composed_select.test | RUN | 0.679466 | 3.656108 | 3.302628 | 0.001372 | 0.001465 | 0.001490 |
| config.test | RUN | 0.302139 | 2.452446 | 1.495609 | 0.001332 | 0.001383 | 0.001294 |
| config_select.test | RUN | 0.350331 | 2.490161 | 1.608535 | 0.001371 | 0.001332 | 0.001231 |
| connect.test | LINK | 1.095835 | 8.051124 | 7.142734 | — | — | — |
| connect_select.test | LINK | 1.113963 | 7.992763 | 7.032812 | — | — | — |
| connect_pipe.test | RUN | 0.593508 | 3.053679 | 2.646475 | 0.001334 | 0.001584 | 0.001273 |
| connect_pipe_select.test | RUN | 0.610202 | 3.109130 | 2.751069 | 0.001266 | 0.001340 | 0.001387 |
| consign.test | RUN | 0.515861 | 2.977142 | 2.429437 | 0.001493 | 0.001474 | 0.001333 |
| consign_select.test | RUN | 0.521023 | 2.988765 | 2.376110 | 0.001318 | 0.001316 | 0.001401 |
| coroutine.test | LINK | 0.110765 | 0.285826 | 0.337398 | — | — | — |
| coroutine_select.test | LINK | 0.115807 | 0.281779 | 0.333030 | — | — | — |
| deadline_timer.test | RUN | 0.757081 | 3.901961 | 3.423524 | 0.002712 | 0.002982 | 0.003008 |
| deadline_timer_select.test | RUN | 0.764602 | 3.821847 | 3.479400 | 0.002305 | 0.002550 | 0.002895 |
| deferred.test | RUN | 0.120534 | 0.268097 | 0.326587 | 0.001255 | 0.001344 | 0.001183 |
| deferred_select.test | RUN | 0.121073 | 0.265164 | 0.330252 | 0.001160 | 0.001246 | 0.001184 |
| detached.test | LINK | 0.136745 | 0.294488 | 0.358969 | — | — | — |
| detached_select.test | LINK | 0.138685 | 0.289046 | 0.361783 | — | — | — |
| disposition.test | RUN | 0.158634 | 0.708572 | 0.663782 | 0.000993 | 0.001331 | 0.001282 |
| disposition_select.test | RUN | 0.128126 | 0.694300 | 0.669954 | 0.000969 | 0.001200 | 0.001298 |
| error.test | RUN | 0.118052 | 0.678226 | 0.608256 | 0.000962 | 0.001361 | 0.001307 |
| error_select.test | RUN | 0.118202 | 0.667743 | 0.612399 | 0.000940 | 0.001261 | 0.001410 |
| file_base.test | LINK | 0.146899 | 0.549043 | 0.629980 | — | — | — |
| file_base_select.test | LINK | 0.146861 | 0.554307 | 0.611540 | — | — | — |
| fwd_first.test | LINK | 0.344942 | 0.877775 | 1.166425 | — | — | — |
| fwd_last.test | LINK | 0.340217 | 0.852660 | 1.179814 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.127938 | 0.318511 | 0.415329 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.125700 | 0.317458 | 0.419394 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.549514 | 2.976985 | 2.439379 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.548549 | 3.105732 | 2.478198 | — | — | — |
| generic_raw_protocol.test | LINK | 0.561688 | 2.986835 | 2.443772 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.559001 | 3.099728 | 2.453637 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.474526 | 2.519469 | 2.098063 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.479598 | 2.573623 | 2.113255 | — | — | — |
| generic_stream_protocol.test | LINK | 0.505121 | 2.711466 | 2.254522 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.509641 | 2.804428 | 2.257732 | — | — | — |
| high_resolution_timer.test | LINK | 0.214152 | 0.478932 | 0.646497 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.219748 | 0.493249 | 0.666053 | — | — | — |
| immediate.test | LINK | 0.150793 | 0.362838 | 0.400597 | — | — | — |
| immediate_select.test | LINK | 0.147156 | 0.370146 | 0.400977 | — | — | — |
| inline_executor.test | RUN | 0.183525 | 0.577754 | 0.610732 | 0.000966 | 0.000967 | 0.000951 |
| inline_executor_select.test | RUN | 0.183355 | 0.576179 | 0.613185 | 0.000969 | 0.000990 | 0.000954 |
| inline_or_executor.test | RUN | 0.300445 | 1.767314 | 1.209455 | 0.000995 | 0.000962 | 0.000918 |
| inline_or_executor_select.test | RUN | 0.310442 | 1.798116 | 1.326721 | 0.000922 | 0.000966 | 0.000925 |
| io_context.test | RUN | 0.443167 | 2.715480 | 2.124942 | 0.001885 | 0.001917 | 0.002143 |
| io_context_select.test | RUN | 0.447059 | 2.630718 | 2.159140 | 0.001685 | 0.001820 | 0.001736 |
| io_context_strand.test | RUN | 0.419812 | 2.271093 | 1.869490 | 0.001782 | 0.001719 | 0.001769 |
| io_context_strand_select.test | RUN | 0.425060 | 2.265486 | 1.881852 | 0.001636 | 0.001614 | 0.001801 |
| ip_address.test | LINK | 0.154287 | 0.511117 | 0.522067 | — | — | — |
| ip_address_select.test | LINK | 0.154056 | 0.513002 | 0.525618 | — | — | — |
| ip_address_v4.test | LINK | 0.157288 | 0.542567 | 0.803357 | — | — | — |
| ip_address_v4_select.test | LINK | 0.153189 | 0.533151 | 0.716405 | — | — | — |
| ip_address_v6.test | LINK | 0.176421 | 0.701274 | 1.109483 | — | — | — |
| ip_address_v6_select.test | LINK | 0.173344 | 0.706396 | 1.142107 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.135041 | 0.335885 | 0.713537 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.131578 | 0.332411 | 0.721920 | — | — | — |
| ip_basic_resolver.test | LINK | 0.220098 | 0.483729 | 1.079193 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.222298 | 0.518886 | 1.094455 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.072775 | 0.223575 | 0.297525 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.072333 | 0.220084 | 0.295966 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.134405 | 0.439758 | 0.692084 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.131124 | 0.494960 | 0.683884 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.125968 | 0.477224 | 0.679141 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.123961 | 0.479793 | 0.659503 | — | — | — |
| ip_host_name.test | RUN | 0.136202 | 0.654882 | 0.766020 | 0.000921 | 0.001335 | 0.001152 |
| ip_host_name_select.test | RUN | 0.133324 | 0.654172 | 0.745701 | 0.000923 | 0.001254 | 0.001324 |
| ip_icmp.test | RUN | 0.688705 | 6.247604 | 5.208382 | 0.000971 | 0.001142 | 0.001492 |
| ip_icmp_select.test | RUN | 0.686397 | 6.346267 | 4.976649 | 0.000952 | 0.001268 | 0.001278 |
| ip_multicast.test | RUN | 0.383536 | 3.173227 | 2.828153 | 0.001060 | 0.001622 | 0.001463 |
| ip_multicast_select.test | RUN | 0.389527 | 3.171953 | 2.839137 | 0.000989 | 0.001563 | 0.001229 |
| ip_resolver_query_base.test | LINK | 0.082823 | 0.258299 | 0.318775 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.082968 | 0.256565 | 0.317260 | — | — | — |
| ip_tcp.test | RUN | 1.014887 | 9.419280 | 7.964275 | 0.001401 | 0.001750 | 0.002019 |
| ip_tcp_select.test | RUN | 1.026865 | 9.729326 | 7.676644 | 0.001287 | 0.001842 | 0.001874 |
| ip_udp.test | RUN | 0.729376 | 6.598307 | 5.348566 | 0.001117 | 0.001466 | 0.001352 |
| ip_udp_select.test | RUN | 0.731385 | 6.732218 | 5.300393 | 0.001140 | 0.001463 | 0.001292 |
| ip_unicast.test | RUN | 0.359519 | 2.855476 | 2.474947 | 0.001027 | 0.001340 | 0.001528 |
| ip_unicast_select.test | RUN | 0.358358 | 2.879257 | 2.483135 | 0.001014 | 0.001311 | 0.001327 |
| ip_v6_only.test | RUN | 0.373305 | 2.978901 | 2.599717 | 0.001039 | 0.001374 | 0.001499 |
| ip_v6_only_select.test | RUN | 0.380752 | 3.047861 | 2.602959 | 0.001041 | 0.001414 | 0.001280 |
| is_read_buffered.test | RUN | 0.253620 | 0.848964 | 1.331775 | 0.000893 | 0.001165 | 0.001228 |
| is_read_buffered_select.test | RUN | 0.256989 | 0.877681 | 1.392489 | 0.000909 | 0.001039 | 0.001152 |
| is_write_buffered.test | RUN | 0.252584 | 0.877517 | 1.288038 | 0.000948 | 0.001191 | 0.001366 |
| is_write_buffered_select.test | RUN | 0.259536 | 0.889011 | 1.331694 | 0.000845 | 0.001250 | 0.001254 |
| local_basic_endpoint.test | LINK | 0.126502 | 0.479249 | 0.684538 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.126809 | 0.480162 | 0.671534 | — | — | — |
| local_connect_pair.test | LINK | 0.341962 | 2.885001 | 2.321946 | — | — | — |
| local_connect_pair_select.test | LINK | 0.348499 | 2.895172 | 2.280015 | — | — | — |
| local_datagram_protocol.test | LINK | 0.461987 | 3.720854 | 3.326447 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.476489 | 3.719668 | 3.263466 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.478484 | 3.734600 | 3.342794 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.475587 | 3.761383 | 3.372930 | — | — | — |
| local_stream_protocol.test | LINK | 0.444456 | 3.523254 | 3.185468 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.450031 | 3.522488 | 3.167150 | — | — | — |
| placeholders.test | LINK | 0.081569 | 0.260024 | 0.322633 | — | — | — |
| placeholders_select.test | LINK | 0.080989 | 0.259693 | 0.321093 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.222713 | 0.744255 | 0.976523 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.227014 | 0.787839 | 1.188637 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.225145 | 0.740719 | 0.985080 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.228910 | 0.783207 | 1.195296 | — | — | — |
| posix_descriptor_base.test | LINK | 0.087462 | 0.271867 | 0.317780 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.086846 | 0.269744 | 0.319804 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.458851 | 3.618290 | 3.136240 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.468576 | 3.675335 | 3.178027 | — | — | — |
| prepend.test | RUN | 0.462641 | 2.894790 | 2.478756 | 0.001484 | 0.001390 | 0.001363 |
| prepend_select.test | RUN | 0.471333 | 3.008041 | 2.469669 | 0.001251 | 0.001428 | 0.001239 |
| random_access_file.test | LINK | 0.298267 | 0.653872 | 0.801305 | — | — | — |
| random_access_file_select.test | LINK | 0.311532 | 0.700699 | 0.995581 | — | — | — |
| read.test | RUN | 1.655355 | 18.332767 | 14.341829 | 0.001936 | 0.002036 | 0.001810 |
| read_select.test | RUN | 1.678188 | 18.615215 | 14.271789 | 0.001764 | 0.001862 | 0.001894 |
| read_at.test | RUN | 1.670784 | 23.735778 | 19.292844 | 0.002102 | 0.002370 | 0.002226 |
| read_at_select.test | RUN | 1.690032 | 24.238564 | 19.146146 | 0.001978 | 0.002305 | 0.002140 |
| read_until.test | RUN | 0.866315 | 7.073150 | 5.310956 | 0.001803 | 0.001422 | 0.001366 |
| read_until_select.test | RUN | 0.882202 | 7.214709 | 5.372392 | 0.001416 | 0.001413 | 0.001448 |
| readable_pipe.test | LINK | 0.536729 | 2.958419 | 2.446129 | — | — | — |
| readable_pipe_select.test | LINK | 0.563873 | 3.134601 | 2.594797 | — | — | — |
| recycling_allocator.test | RUN | 0.159640 | 0.410717 | 0.468144 | 0.001263 | 0.001204 | 0.001142 |
| recycling_allocator_select.test | RUN | 0.164275 | 0.415491 | 0.471032 | 0.001194 | 0.001264 | 0.001233 |
| redirect_disposition.test | LINK | 0.702409 | 4.090423 | 3.614086 | — | — | — |
| redirect_disposition_select.test | LINK | 0.717762 | 4.112480 | 3.613949 | — | — | — |
| redirect_error.test | LINK | 0.633799 | 3.430723 | 3.237944 | — | — | — |
| redirect_error_select.test | LINK | 0.643561 | 3.439235 | 3.211039 | — | — | — |
| registered_buffer.test | LINK | 0.154282 | 0.332168 | 0.426450 | — | — | — |
| registered_buffer_select.test | LINK | 0.155504 | 0.334353 | 0.428419 | — | — | — |
| signal_set.test | RUN | 0.524796 | 2.867362 | 2.273491 | 0.001265 | 0.001243 | 0.001343 |
| signal_set_select.test | RUN | 0.540132 | 2.967146 | 2.501573 | 0.001258 | 0.001224 | 0.001235 |
| signal_set_base.test | LINK | 0.125675 | 0.261597 | 0.307048 | — | — | — |
| signal_set_base_select.test | LINK | 0.126016 | 0.258531 | 0.310495 | — | — | — |
| socket_base.test | RUN | 0.638647 | 4.206504 | 3.451037 | 0.001599 | 0.001438 | 0.001391 |
| socket_base_select.test | RUN | 0.651528 | 4.163285 | 3.425787 | 0.001338 | 0.001449 | 0.001360 |
| spawn.test | RUN | 1.109323 | 6.954170 | 5.875337 | 0.001568 | 0.001456 | 0.001694 |
| spawn_select.test | RUN | 1.133561 | 6.848828 | 5.849257 | 0.001570 | 0.001368 | 0.001509 |
| static_thread_pool.test | RUN | 0.287735 | 0.634846 | 0.775118 | 0.001255 | 0.001331 | 0.001275 |
| static_thread_pool_select.test | RUN | 0.296131 | 0.687809 | 0.991389 | 0.001166 | 0.001214 | 0.001303 |
| steady_timer.test | LINK | 0.318277 | 0.714436 | 1.074267 | — | — | — |
| steady_timer_select.test | LINK | 0.324582 | 0.739228 | 1.099523 | — | — | — |
| strand.test | RUN | 0.690473 | 3.920468 | 3.610932 | 0.002092 | 0.002002 | 0.002143 |
| strand_select.test | RUN | 0.711628 | 3.936049 | 3.617252 | 0.002049 | 0.002109 | 0.002077 |
| stream_file.test | LINK | 0.298157 | 0.658698 | 0.787612 | — | — | — |
| stream_file_select.test | LINK | 0.312712 | 0.678611 | 1.001288 | — | — | — |
| streambuf.test | RUN | 0.156297 | 0.445436 | 0.559201 | 0.000901 | 0.000966 | 0.001294 |
| streambuf_select.test | RUN | 0.143898 | 0.394399 | 0.560038 | 0.000876 | 0.000912 | 0.001228 |
| system_timer.test | LINK | 0.442375 | 2.519652 | 2.465665 | — | — | — |
| system_timer_select.test | LINK | 0.451092 | 2.443996 | 2.166547 | — | — | — |
| system_context.test | LINK | 0.196351 | 0.420598 | 0.478732 | — | — | — |
| system_context_select.test | LINK | 0.203367 | 0.453860 | 0.606888 | — | — | — |
| system_executor.test | LINK | 0.260161 | 1.416875 | 0.970915 | — | — | — |
| system_executor_select.test | LINK | 0.272903 | 1.392916 | 1.089183 | — | — | — |
| this_coro.test | LINK | 0.073622 | 0.159102 | 0.185573 | — | — | — |
| this_coro_select.test | LINK | 0.073599 | 0.160717 | 0.188077 | — | — | — |
| thread_pool.test | RUN | 0.314504 | 1.826858 | 1.281337 | 0.001567 | 0.001516 | 0.001640 |
| thread_pool_select.test | RUN | 0.323877 | 1.858832 | 1.359242 | 0.001576 | 0.001517 | 0.001653 |
| time_traits.test | LINK | 0.162438 | 0.330699 | 0.385298 | — | — | — |
| time_traits_select.test | LINK | 0.163041 | 0.329040 | 0.379696 | — | — | — |
| ts_buffer.test | LINK | 0.158141 | 0.398933 | 0.411571 | — | — | — |
| ts_buffer_select.test | LINK | 0.158934 | 0.552438 | 0.404955 | — | — | — |
| ts_executor.test | LINK | 0.224621 | 0.781969 | 0.652186 | — | — | — |
| ts_executor_select.test | LINK | 0.234414 | 0.828598 | 0.765385 | — | — | — |
| ts_internet.test | LINK | 0.247407 | 0.866543 | 0.909520 | — | — | — |
| ts_internet_select.test | LINK | 0.252622 | 0.866290 | 0.908352 | — | — | — |
| ts_io_context.test | LINK | 0.200258 | 0.656236 | 0.738907 | — | — | — |
| ts_io_context_select.test | LINK | 0.208054 | 0.692953 | 0.973719 | — | — | — |
| ts_net.test | LINK | 0.295997 | 1.014452 | 1.603635 | — | — | — |
| ts_net_select.test | LINK | 0.302444 | 1.057644 | 1.609789 | — | — | — |
| ts_netfwd.test | LINK | 0.297438 | 1.030164 | 1.593522 | — | — | — |
| ts_netfwd_select.test | LINK | 0.301287 | 1.071658 | 1.614949 | — | — | — |
| ts_socket.test | LINK | 0.246403 | 0.807844 | 1.221012 | — | — | — |
| ts_socket_select.test | LINK | 0.248062 | 0.830833 | 1.247630 | — | — | — |
| ts_timer.test | LINK | 0.218511 | 0.722293 | 1.050282 | — | — | — |
| ts_timer_select.test | LINK | 0.222667 | 0.746437 | 1.071136 | — | — | — |
| use_awaitable.test | LINK | 0.074265 | 0.239388 | 0.293240 | — | — | — |
| use_awaitable_select.test | LINK | 0.072764 | 0.238032 | 0.292468 | — | — | — |
| wait_traits.test | LINK | 0.075016 | 0.245061 | 0.295742 | — | — | — |
| wait_traits_select.test | LINK | 0.073994 | 0.237202 | 0.294973 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.073848 | 0.241129 | 0.297316 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.074002 | 0.247779 | 0.288936 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.073667 | 0.240418 | 0.306179 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.075229 | 0.242213 | 0.302717 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.074029 | 0.243167 | 0.296350 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.074023 | 0.239277 | 0.287714 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.075066 | 0.243192 | 0.276628 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.074541 | 0.241129 | 0.264724 | — | — | — |
| windows_object_handle.test | LINK | 0.208076 | 0.664062 | 0.796110 | — | — | — |
| windows_object_handle_select.test | LINK | 0.212488 | 0.697568 | 0.988418 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.214570 | 0.703724 | 0.877030 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.222271 | 0.744192 | 1.064197 | — | — | — |
| windows_random_access_handle.test | LINK | 0.205009 | 0.665214 | 0.793094 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.215705 | 0.696671 | 1.007823 | — | — | — |
| windows_stream_handle.test | LINK | 0.205227 | 0.670029 | 0.786804 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.212116 | 0.707999 | 0.995286 | — | — | — |
| writable_pipe.test | LINK | 0.413278 | 2.935440 | 2.577012 | — | — | — |
| writable_pipe_select.test | LINK | 0.468734 | 3.055116 | 2.651508 | — | — | — |
| write.test | RUN | 1.693384 | 15.151803 | 14.207036 | 0.001882 | 0.001864 | 0.001918 |
| write_select.test | RUN | 1.697815 | 15.479043 | 14.139531 | 0.001812 | 0.002044 | 0.001720 |
| write_at.test | RUN | 1.741616 | 20.393758 | 18.049124 | 0.002046 | 0.001972 | 0.002030 |
| write_at_select.test | RUN | 1.737385 | 20.590716 | 17.990418 | 0.001970 | 0.002055 | 0.002037 |
| any_executor.test | RUN | 0.680817 | 6.696901 | 5.874150 | 0.001984 | 0.001965 | 0.001766 |
| blocking.test | RUN | 1.511145 | 9.012962 | 11.598972 | 0.003424 | 0.003094 | 0.003464 |
| blocking_adaptation.test | RUN | 0.765332 | 3.728187 | 5.349115 | 0.002210 | 0.002066 | 0.002266 |
| context_as.test | RUN | 0.440616 | 2.703420 | 1.821694 | 0.001382 | 0.001524 | 0.001452 |
| executor.test | RUN | 0.113166 | 0.243502 | 0.294400 | 0.001226 | 0.001221 | 0.001348 |
| inline_exception_handling.test | RUN | 1.457281 | 8.433077 | 11.463177 | 0.002421 | 0.002281 | 0.002412 |
| invocable_archetype.test | RUN | 0.114225 | 0.238531 | 0.297292 | 0.001279 | 0.001139 | 0.001194 |
| mapping.test | RUN | 1.524242 | 7.945191 | 11.787530 | 0.002457 | 0.002312 | 0.002481 |
| outstanding_work.test | RUN | 0.705964 | 3.549831 | 5.082794 | 0.002302 | 0.001867 | 0.002134 |
| prefer_only.test | RUN | 0.226422 | 1.427887 | 1.109113 | 0.001291 | 0.001301 | 0.001228 |
| relationship.test | RUN | 0.603391 | 3.489094 | 4.738075 | 0.001440 | 0.001996 | 0.002112 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.002×, 1.000× | 1.008× |
| clang | 0.984× | 0.988×, 0.979× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 5 | 0.001221s | 0.001234s | 0.001234s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001193s | 0.001202s | 0.001236s | byte equality observed |
| any_completion_handler.test | 7 | 0.001050s | 0.001020s | 0.001037s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001034s | 0.001000s | 0.001027s | byte equality observed |
| any_io_executor.test | 6 | 0.001241s | 0.001195s | 0.001243s | byte equality observed |
| any_io_executor_select.test | 4 | 0.001223s | 0.001261s | 0.001251s | byte equality observed |
| append.test | 10 | 0.001001s | 0.000962s | 0.000978s | byte equality observed |
| append_select.test | 10 | 0.000974s | 0.000974s | 0.000980s | byte equality observed |
| as_tuple.test | 9 | 0.001048s | 0.001015s | 0.001046s | byte equality observed |
| as_tuple_select.test | 6 | 0.001011s | 0.000960s | 0.000995s | byte equality observed |
| bind_allocator.test | 1 | 0.001547s | 0.001493s | 0.001531s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001201s | 0.001151s | 0.001258s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000913s | 0.000909s | 0.000929s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000819s | 0.000807s | 0.000813s | byte equality observed |
| bind_executor.test | 1 | 0.001579s | 0.001576s | 0.001619s | byte equality observed |
| bind_executor_select.test | 1 | 0.001861s | 0.001830s | 0.001893s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000934s | 0.000917s | 0.000912s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000890s | 0.000879s | 0.000866s | byte equality observed |
| buffer.test | 10 | 0.000846s | 0.000865s | 0.000868s | byte equality observed |
| buffer_select.test | 10 | 0.000849s | 0.000835s | 0.000836s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001037s | 0.001002s | 0.001045s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001022s | 0.001007s | 0.000991s | byte equality observed |
| buffered_stream.test | 10 | 0.001044s | 0.001014s | 0.000998s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001033s | 0.001001s | 0.001011s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001014s | 0.001006s | 0.001019s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000990s | 0.001000s | 0.000990s | byte equality observed |
| buffers_iterator.test | 10 | 0.000823s | 0.000795s | 0.000812s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000799s | 0.000764s | 0.000815s | byte equality observed |
| cancel_after.test | 1 | 0.003755s | 0.003472s | 0.003837s | byte equality observed |
| cancel_after_select.test | 1 | 0.003139s | 0.002859s | 0.003086s | byte equality observed |
| cancel_at.test | 1 | 0.003782s | 0.003755s | 0.004032s | byte equality observed |
| cancel_at_select.test | 1 | 0.003850s | 0.003674s | 0.003853s | byte equality observed |
| co_composed.test | 10 | 0.000877s | 0.000871s | 0.000881s | byte equality observed |
| co_composed_select.test | 10 | 0.000805s | 0.000827s | 0.000834s | byte equality observed |
| compose.test | 1 | 0.001608s | 0.001603s | 0.001633s | byte equality observed |
| compose_select.test | 1 | 0.001261s | 0.001269s | 0.001332s | byte equality observed |
| composed.test | 1 | 0.001954s | 0.001850s | 0.001916s | byte equality observed |
| composed_select.test | 1 | 0.001401s | 0.001465s | 0.001392s | byte equality observed |
| config.test | 10 | 0.000933s | 0.000964s | 0.000927s | byte equality observed |
| config_select.test | 10 | 0.000887s | 0.000904s | 0.000870s | byte equality observed |
| connect_pipe.test | 10 | 0.000890s | 0.000884s | 0.000922s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000888s | 0.000866s | 0.000879s | byte equality observed |
| consign.test | 10 | 0.000872s | 0.000864s | 0.000908s | byte equality observed |
| consign_select.test | 10 | 0.000828s | 0.000858s | 0.000856s | byte equality observed |
| deadline_timer.test | 1 | 0.002427s | 0.002414s | 0.002442s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002167s | 0.002027s | 0.002181s | byte equality observed |
| deferred.test | 10 | 0.000841s | 0.000790s | 0.000857s | byte equality observed |
| deferred_select.test | 10 | 0.000758s | 0.000745s | 0.000756s | byte equality observed |
| disposition.test | 10 | 0.000799s | 0.000808s | 0.000793s | byte equality observed |
| disposition_select.test | 10 | 0.000805s | 0.000802s | 0.000786s | byte equality observed |
| error.test | 10 | 0.000771s | 0.000767s | 0.000768s | byte equality observed |
| error_select.test | 10 | 0.000756s | 0.000774s | 0.000766s | byte equality observed |
| inline_executor.test | 10 | 0.000779s | 0.000781s | 0.000769s | byte equality observed |
| inline_executor_select.test | 10 | 0.000780s | 0.000771s | 0.000772s | byte equality observed |
| inline_or_executor.test | 10 | 0.000796s | 0.000789s | 0.000785s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000791s | 0.000789s | 0.000771s | byte equality observed |
| io_context.test | 1 | 0.001943s | 0.001894s | 0.001952s | byte equality observed |
| io_context_select.test | 1 | 0.002220s | 0.002208s | 0.002182s | byte equality observed |
| io_context_strand.test | 1 | 0.002180s | 0.002180s | 0.002226s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001860s | 0.001839s | 0.001871s | byte equality observed |
| ip_host_name.test | 10 | 0.000854s | 0.000852s | 0.000850s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000750s | 0.000768s | 0.000770s | byte equality observed |
| ip_icmp.test | 10 | 0.000781s | 0.000787s | 0.000766s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000781s | 0.000787s | 0.000768s | byte equality observed |
| ip_multicast.test | 10 | 0.000861s | 0.000867s | 0.000854s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000844s | 0.000849s | 0.000821s | byte equality observed |
| ip_tcp.test | 10 | 0.001077s | 0.001056s | 0.001059s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001025s | 0.001023s | 0.001007s | byte equality observed |
| ip_udp.test | 10 | 0.000869s | 0.000857s | 0.000854s | byte equality observed |
| ip_udp_select.test | 10 | 0.000867s | 0.000848s | 0.000846s | byte equality observed |
| ip_unicast.test | 10 | 0.000833s | 0.000823s | 0.000824s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000823s | 0.000797s | 0.000808s | byte equality observed |
| ip_v6_only.test | 10 | 0.000829s | 0.000829s | 0.000826s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000821s | 0.000804s | 0.000807s | byte equality observed |
| is_read_buffered.test | 10 | 0.000770s | 0.000737s | 0.000750s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000751s | 0.000751s | 0.000756s | byte equality observed |
| is_write_buffered.test | 10 | 0.000769s | 0.000744s | 0.000754s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000759s | 0.000755s | 0.000749s | byte equality observed |
| prepend.test | 10 | 0.000826s | 0.000830s | 0.000813s | byte equality observed |
| prepend_select.test | 10 | 0.000800s | 0.000844s | 0.000777s | byte equality observed |
| read.test | 10 | 0.001119s | 0.001156s | 0.001071s | byte equality observed |
| read_at.test | 10 | 0.001327s | 0.001454s | 0.001318s | byte equality observed |
| read_at_select.test | 10 | 0.001334s | 0.001445s | 0.001313s | byte equality observed |
| read_select.test | 10 | 0.001123s | 0.001153s | 0.001089s | byte equality observed |
| read_until.test | 10 | 0.000956s | 0.000948s | 0.000903s | byte equality observed |
| read_until_select.test | 10 | 0.000979s | 0.000955s | 0.000935s | byte equality observed |
| recycling_allocator.test | 10 | 0.000825s | 0.000810s | 0.000823s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000833s | 0.000820s | 0.000783s | byte equality observed |
| signal_set.test | 10 | 0.000860s | 0.000837s | 0.000813s | byte equality observed |
| signal_set_select.test | 10 | 0.000869s | 0.000826s | 0.000801s | byte equality observed |
| socket_base.test | 10 | 0.000908s | 0.000906s | 0.000886s | byte equality observed |
| socket_base_select.test | 10 | 0.000904s | 0.000886s | 0.000902s | byte equality observed |
| spawn.test | 10 | 0.000985s | 0.000984s | 0.001016s | byte equality observed |
| spawn_select.test | 10 | 0.000973s | 0.000967s | 0.000977s | byte equality observed |
| static_thread_pool.test | 10 | 0.000823s | 0.000812s | 0.000808s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000792s | 0.000775s | 0.000788s | byte equality observed |
| strand.test | 1 | 0.001813s | 0.001709s | 0.001821s | byte equality observed |
| strand_select.test | 1 | 0.001501s | 0.001498s | 0.001522s | byte equality observed |
| streambuf.test | 10 | 0.000887s | 0.000854s | 0.000900s | byte equality observed |
| streambuf_select.test | 10 | 0.000844s | 0.000849s | 0.000870s | byte equality observed |
| thread_pool.test | 10 | 0.001538s | 0.001571s | 0.001584s | byte equality observed |
| thread_pool_select.test | 10 | 0.001601s | 0.001558s | 0.001582s | byte equality observed |
| write.test | 10 | 0.001234s | 0.001192s | 0.001171s | byte equality observed |
| write_at.test | 10 | 0.001303s | 0.001317s | 0.001313s | byte equality observed |
| write_at_select.test | 10 | 0.001309s | 0.001301s | 0.001311s | byte equality observed |
| write_select.test | 10 | 0.001181s | 0.001185s | 0.001168s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
