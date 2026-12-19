# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.447485 | 2.684447 | 2.517070 | 0.001988 | 0.002121 | 0.002290 |
| any_completion_executor_select.test | RUN | 0.472105 | 2.759851 | 2.662431 | 0.002214 | 0.001919 | 0.002126 |
| any_completion_handler.test | RUN | 0.525144 | 2.606408 | 2.334705 | 0.001681 | 0.001768 | 0.001535 |
| any_completion_handler_select.test | RUN | 0.561121 | 2.724094 | 2.487785 | 0.001694 | 0.001747 | 0.001739 |
| any_io_executor.test | RUN | 0.485418 | 3.056296 | 2.817775 | 0.001768 | 0.002163 | 0.002774 |
| any_io_executor_select.test | RUN | 0.508397 | 3.023504 | 2.936353 | 0.001951 | 0.001745 | 0.002018 |
| append.test | RUN | 0.462166 | 2.451996 | 2.132944 | 0.001670 | 0.001600 | 0.001574 |
| append_select.test | RUN | 0.462660 | 2.575159 | 2.159362 | 0.001652 | 0.001736 | 0.001648 |
| as_tuple.test | RUN | 0.573375 | 3.078626 | 3.008674 | 0.001641 | 0.001822 | 0.001581 |
| as_tuple_select.test | RUN | 0.597633 | 3.053672 | 2.956855 | 0.001530 | 0.001580 | 0.001635 |
| associated_allocator.test | LINK | 0.134100 | 0.247806 | 0.319287 | — | — | — |
| associated_allocator_select.test | LINK | 0.136111 | 0.242392 | 0.312985 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.141413 | 0.264956 | 0.341035 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.142961 | 0.261310 | 0.336870 | — | — | — |
| associated_executor.test | LINK | 0.225022 | 0.463527 | 0.543850 | — | — | — |
| associated_executor_select.test | LINK | 0.239887 | 0.470883 | 0.558591 | — | — | — |
| associated_immediate_executor.test | LINK | 0.242078 | 0.434229 | 0.499758 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.223346 | 0.439140 | 0.494016 | — | — | — |
| associator.test | LINK | 0.110536 | 0.221546 | 0.273781 | — | — | — |
| associator_select.test | LINK | 0.116939 | 0.209092 | 0.266211 | — | — | — |
| awaitable.test | LINK | 0.113425 | 0.208988 | 0.260680 | — | — | — |
| awaitable_select.test | LINK | 0.108503 | 0.217451 | 0.259250 | — | — | — |
| basic_datagram_socket.test | LINK | 0.318213 | 0.638264 | 0.960934 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.320725 | 0.665725 | 0.994028 | — | — | — |
| basic_deadline_timer.test | LINK | 0.379238 | 0.776152 | 1.094083 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.386243 | 0.791739 | 1.121692 | — | — | — |
| basic_file.test | LINK | 0.110199 | 0.211365 | 0.256608 | — | — | — |
| basic_file_select.test | LINK | 0.108022 | 0.215657 | 0.272414 | — | — | — |
| basic_random_access_file.test | LINK | 0.109694 | 0.204323 | 0.261435 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.107964 | 0.214531 | 0.252017 | — | — | — |
| basic_raw_socket.test | LINK | 0.314026 | 0.510692 | 0.979125 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.318467 | 0.656069 | 1.016379 | — | — | — |
| basic_readable_pipe.test | LINK | 0.310310 | 0.635301 | 0.833767 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.317473 | 0.660221 | 1.033126 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.310032 | 0.646987 | 0.955797 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.328800 | 0.677938 | 0.993305 | — | — | — |
| basic_signal_set.test | LINK | 0.313013 | 0.618985 | 0.767719 | — | — | — |
| basic_signal_set_select.test | LINK | 0.323607 | 0.636270 | 0.941507 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.315329 | 0.640574 | 0.988950 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.327014 | 0.685880 | 1.005314 | — | — | — |
| basic_stream_file.test | LINK | 0.109657 | 0.216428 | 0.255903 | — | — | — |
| basic_stream_file_select.test | LINK | 0.106333 | 0.210857 | 0.260581 | — | — | — |
| basic_stream_socket.test | LINK | 0.315236 | 0.661644 | 0.968967 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.319847 | 0.680202 | 0.983779 | — | — | — |
| basic_streambuf.test | LINK | 0.155208 | 0.302385 | 0.374337 | — | — | — |
| basic_streambuf_select.test | LINK | 0.156340 | 0.303478 | 0.370545 | — | — | — |
| basic_waitable_timer.test | LINK | 0.347913 | 0.607884 | 0.933908 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.353689 | 0.625760 | 0.954554 | — | — | — |
| basic_writable_pipe.test | LINK | 0.350002 | 0.629626 | 0.869965 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.333194 | 0.673420 | 1.051774 | — | — | — |
| bind_allocator.test | RUN | 0.502793 | 2.522323 | 2.344586 | 0.001827 | 0.002024 | 0.001927 |
| bind_allocator_select.test | RUN | 0.494867 | 2.523448 | 2.324989 | 0.001490 | 0.001510 | 0.001828 |
| bind_cancellation_slot.test | RUN | 0.503031 | 2.550339 | 2.338293 | 0.001137 | 0.001310 | 0.001241 |
| bind_cancellation_slot_select.test | RUN | 0.508793 | 2.588987 | 2.263969 | 0.001235 | 0.001275 | 0.001221 |
| bind_executor.test | RUN | 0.344685 | 1.760414 | 1.469088 | 0.001672 | 0.001871 | 0.001902 |
| bind_executor_select.test | RUN | 0.350631 | 1.814236 | 1.443926 | 0.001468 | 0.001748 | 0.001650 |
| bind_immediate_executor.test | RUN | 0.271995 | 1.488718 | 0.922074 | 0.003790 | 0.001222 | 0.001211 |
| bind_immediate_executor_select.test | RUN | 0.279348 | 1.458798 | 1.006336 | 0.001176 | 0.001151 | 0.001189 |
| buffer.test | RUN | 0.159247 | 0.613141 | 0.533338 | 0.001179 | 0.001205 | 0.001226 |
| buffer_select.test | RUN | 0.159821 | 0.625450 | 0.537681 | 0.001134 | 0.001038 | 0.001173 |
| buffer_registration.test | LINK | 0.135452 | 0.308396 | 0.318416 | — | — | — |
| buffer_registration_select.test | LINK | 0.132407 | 0.313220 | 0.325796 | — | — | — |
| buffered_read_stream.test | RUN | 0.548756 | 4.001282 | 3.148199 | 0.001611 | 0.003867 | 0.001970 |
| buffered_read_stream_select.test | RUN | 0.556766 | 3.995092 | 3.086009 | 0.001463 | 0.003812 | 0.001897 |
| buffered_stream.test | RUN | 0.686787 | 6.561126 | 5.898749 | 0.001601 | 0.001917 | 0.002096 |
| buffered_stream_select.test | RUN | 0.694246 | 6.624195 | 5.719783 | 0.001564 | 0.001930 | 0.002017 |
| buffered_write_stream.test | RUN | 0.899499 | 5.363437 | 5.075018 | 0.001972 | 0.001806 | 0.001798 |
| buffered_write_stream_select.test | RUN | 0.909832 | 5.342807 | 4.899594 | 0.001623 | 0.001955 | 0.001975 |
| buffers_iterator.test | RUN | 0.196980 | 0.492904 | 0.796581 | 0.001643 | 0.001305 | 0.001293 |
| buffers_iterator_select.test | RUN | 0.201863 | 0.477253 | 0.782367 | 0.001464 | 0.001438 | 0.001324 |
| cancel_after.test | RUN | 0.738297 | 4.101533 | 3.627869 | 0.002615 | 0.002592 | 0.002216 |
| cancel_after_select.test | RUN | 0.746055 | 4.121337 | 3.620302 | 0.002617 | 0.002320 | 0.002148 |
| cancel_at.test | RUN | 0.570950 | 3.928768 | 3.622502 | 0.002292 | 0.002194 | 0.002046 |
| cancel_at_select.test | RUN | 0.590460 | 3.916440 | 3.578758 | 0.002026 | 0.002314 | 0.001782 |
| cancellation_signal.test | LINK | 0.097572 | 0.176297 | 0.305783 | — | — | — |
| cancellation_signal_select.test | LINK | 0.100717 | 0.175288 | 0.321180 | — | — | — |
| cancellation_state.test | LINK | 0.097598 | 0.178773 | 0.326482 | — | — | — |
| cancellation_state_select.test | LINK | 0.096307 | 0.178901 | 0.333832 | — | — | — |
| cancellation_type.test | LINK | 0.104926 | 0.207139 | 0.264571 | — | — | — |
| cancellation_type_select.test | LINK | 0.106405 | 0.205040 | 0.254511 | — | — | — |
| co_composed.test | RUN | 0.107476 | 0.204183 | 0.262380 | 0.001350 | 0.001276 | 0.001332 |
| co_composed_select.test | RUN | 0.108950 | 0.208263 | 0.265838 | 0.001353 | 0.001302 | 0.001229 |
| co_spawn.test | LINK | 0.110770 | 0.205908 | 0.265508 | — | — | — |
| co_spawn_select.test | LINK | 0.112058 | 0.205330 | 0.258987 | — | — | — |
| completion_condition.test | LINK | 0.146242 | 0.267944 | 0.358659 | — | — | — |
| completion_condition_select.test | LINK | 0.142339 | 0.266948 | 0.352611 | — | — | — |
| compose.test | RUN | 0.600449 | 3.063501 | 2.894041 | 0.001857 | 0.001354 | 0.001871 |
| compose_select.test | RUN | 0.604149 | 3.027556 | 2.899205 | 0.001976 | 0.001742 | 0.001520 |
| composed.test | RUN | 0.594602 | 3.074127 | 2.879195 | 0.001528 | 0.001279 | 0.001645 |
| composed_select.test | RUN | 0.609778 | 3.000650 | 2.860604 | 0.001226 | 0.001684 | 0.001365 |
| config.test | RUN | 0.315642 | 2.065282 | 1.289146 | 0.001719 | 0.001481 | 0.001608 |
| config_select.test | RUN | 0.363590 | 2.110599 | 1.447665 | 0.001605 | 0.001620 | 0.001525 |
| connect.test | LINK | 0.930547 | 6.753195 | 6.156001 | — | — | — |
| connect_select.test | LINK | 0.939333 | 6.712925 | 6.123997 | — | — | — |
| connect_pipe.test | RUN | 0.523252 | 2.703102 | 2.280502 | 0.001784 | 0.001691 | 0.001722 |
| connect_pipe_select.test | RUN | 0.538773 | 2.769969 | 2.389789 | 0.001627 | 0.001716 | 0.001648 |
| consign.test | RUN | 0.463816 | 2.487589 | 2.048232 | 0.001706 | 0.001770 | 0.001624 |
| consign_select.test | RUN | 0.473617 | 2.535631 | 2.049557 | 0.001336 | 0.001737 | 0.001412 |
| coroutine.test | LINK | 0.107910 | 0.248196 | 0.280849 | — | — | — |
| coroutine_select.test | LINK | 0.115828 | 0.244391 | 0.294636 | — | — | — |
| deadline_timer.test | RUN | 0.659385 | 3.275758 | 2.903609 | 0.003133 | 0.002618 | 0.002610 |
| deadline_timer_select.test | RUN | 0.672484 | 3.260571 | 2.879578 | 0.002589 | 0.002252 | 0.002581 |
| deferred.test | RUN | 0.116431 | 0.236703 | 0.294332 | 0.001413 | 0.001672 | 0.001478 |
| deferred_select.test | RUN | 0.117129 | 0.229226 | 0.277036 | 0.001267 | 0.001634 | 0.001455 |
| detached.test | LINK | 0.130937 | 0.268264 | 0.308742 | — | — | — |
| detached_select.test | LINK | 0.123750 | 0.271315 | 0.324605 | — | — | — |
| disposition.test | RUN | 0.129989 | 0.618776 | 0.571329 | 0.001197 | 0.001608 | 0.001657 |
| disposition_select.test | RUN | 0.125575 | 0.615084 | 0.589219 | 0.001045 | 0.001372 | 0.001668 |
| error.test | RUN | 0.115212 | 0.572185 | 0.521029 | 0.001162 | 0.001604 | 0.001556 |
| error_select.test | RUN | 0.114856 | 0.572043 | 0.511409 | 0.001022 | 0.001628 | 0.001568 |
| file_base.test | LINK | 0.143686 | 0.484464 | 0.501568 | — | — | — |
| file_base_select.test | LINK | 0.142062 | 0.428428 | 0.390600 | — | — | — |
| fwd_first.test | LINK | 0.329789 | 0.697652 | 0.986932 | — | — | — |
| fwd_last.test | LINK | 0.323896 | 0.706986 | 0.971264 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.128673 | 0.307912 | 0.357267 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.128629 | 0.302775 | 0.347202 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.471216 | 2.668738 | 2.038383 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.470059 | 2.739264 | 2.019478 | — | — | — |
| generic_raw_protocol.test | LINK | 0.465676 | 2.637436 | 2.028687 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.461646 | 2.722246 | 2.012674 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.418309 | 2.234600 | 1.766884 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.414717 | 2.239168 | 1.759596 | — | — | — |
| generic_stream_protocol.test | LINK | 0.443413 | 2.403186 | 1.953236 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.438608 | 2.447246 | 1.898898 | — | — | — |
| high_resolution_timer.test | LINK | 0.208154 | 0.433855 | 0.554255 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.207143 | 0.456073 | 0.567609 | — | — | — |
| immediate.test | LINK | 0.154068 | 0.332666 | 0.347992 | — | — | — |
| immediate_select.test | LINK | 0.154007 | 0.342187 | 0.343198 | — | — | — |
| inline_executor.test | RUN | 0.176934 | 0.510886 | 0.514176 | 0.001078 | 0.001208 | 0.001141 |
| inline_executor_select.test | RUN | 0.178538 | 0.512945 | 0.515602 | 0.001146 | 0.001203 | 0.001062 |
| inline_or_executor.test | RUN | 0.273546 | 1.532359 | 1.001037 | 0.001192 | 0.001226 | 0.001147 |
| inline_or_executor_select.test | RUN | 0.282193 | 1.548205 | 1.077371 | 0.001068 | 0.001231 | 0.001162 |
| io_context.test | RUN | 0.382086 | 2.311078 | 1.755196 | 0.001724 | 0.001756 | 0.001898 |
| io_context_select.test | RUN | 0.386312 | 2.233028 | 1.737636 | 0.001388 | 0.001517 | 0.001693 |
| io_context_strand.test | RUN | 0.371255 | 1.944727 | 1.582475 | 0.001556 | 0.001504 | 0.001768 |
| io_context_strand_select.test | RUN | 0.371615 | 1.924470 | 1.575767 | 0.001600 | 0.001808 | 0.001683 |
| ip_address.test | LINK | 0.149552 | 0.442677 | 0.438002 | — | — | — |
| ip_address_select.test | LINK | 0.149548 | 0.439015 | 0.444798 | — | — | — |
| ip_address_v4.test | LINK | 0.149935 | 0.468222 | 0.474332 | — | — | — |
| ip_address_v4_select.test | LINK | 0.150030 | 0.471758 | 0.479440 | — | — | — |
| ip_address_v6.test | LINK | 0.169140 | 0.878703 | 0.572010 | — | — | — |
| ip_address_v6_select.test | LINK | 0.169235 | 0.879735 | 0.570344 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.133541 | 0.417550 | 0.555450 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.133430 | 0.415029 | 0.604822 | — | — | — |
| ip_basic_resolver.test | LINK | 0.213584 | 0.605665 | 0.889005 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.214026 | 0.619785 | 0.905517 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.075758 | 0.201217 | 0.266276 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.075801 | 0.202138 | 0.255769 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.130841 | 0.416707 | 0.597016 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.130881 | 0.417863 | 0.602895 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.126156 | 0.406952 | 0.596725 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.127505 | 0.403986 | 0.580548 | — | — | — |
| ip_host_name.test | RUN | 0.133606 | 0.550341 | 0.639275 | 0.002077 | 0.001565 | 0.001436 |
| ip_host_name_select.test | RUN | 0.133591 | 0.549671 | 0.641421 | 0.002147 | 0.001434 | 0.001213 |
| ip_icmp.test | RUN | 0.557238 | 5.285944 | 4.278364 | 0.001152 | 0.001664 | 0.001207 |
| ip_icmp_select.test | RUN | 0.571726 | 5.433058 | 4.170551 | 0.001064 | 0.001656 | 0.001364 |
| ip_multicast.test | RUN | 0.348838 | 2.642780 | 2.316416 | 0.003765 | 0.001625 | 0.001576 |
| ip_multicast_select.test | RUN | 0.348471 | 2.627770 | 2.317563 | 0.002000 | 0.001563 | 0.001388 |
| ip_resolver_query_base.test | LINK | 0.095227 | 0.244036 | 0.276444 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.088589 | 0.242191 | 0.271786 | — | — | — |
| ip_tcp.test | RUN | 0.863429 | 7.833131 | 6.764608 | 0.001717 | 0.002427 | 0.002306 |
| ip_tcp_select.test | RUN | 0.826495 | 8.156880 | 6.579340 | 0.001784 | 0.002368 | 0.002200 |
| ip_udp.test | RUN | 0.601723 | 5.583445 | 4.657831 | 0.001293 | 0.001765 | 0.001570 |
| ip_udp_select.test | RUN | 0.580956 | 5.768153 | 4.557425 | 0.001192 | 0.001832 | 0.001765 |
| ip_unicast.test | RUN | 0.322899 | 2.424254 | 2.090099 | 0.001199 | 0.001881 | 0.001475 |
| ip_unicast_select.test | RUN | 0.326739 | 2.401616 | 2.090165 | 0.001112 | 0.001812 | 0.001531 |
| ip_v6_only.test | RUN | 0.336281 | 2.591693 | 2.178041 | 0.001425 | 0.001801 | 0.001658 |
| ip_v6_only_select.test | RUN | 0.346697 | 2.689468 | 2.154081 | 0.001132 | 0.001885 | 0.001645 |
| is_read_buffered.test | RUN | 0.242378 | 0.801616 | 1.096522 | 0.001188 | 0.001343 | 0.001370 |
| is_read_buffered_select.test | RUN | 0.247159 | 0.837727 | 1.155545 | 0.001094 | 0.001684 | 0.001278 |
| is_write_buffered.test | RUN | 0.241259 | 0.768834 | 1.077692 | 0.001200 | 0.001497 | 0.001508 |
| is_write_buffered_select.test | RUN | 0.249016 | 0.778966 | 1.106851 | 0.001059 | 0.001351 | 0.001522 |
| local_basic_endpoint.test | LINK | 0.130432 | 0.432212 | 0.567554 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.128226 | 0.447582 | 0.585981 | — | — | — |
| local_connect_pair.test | LINK | 0.317590 | 2.443809 | 1.983769 | — | — | — |
| local_connect_pair_select.test | LINK | 0.318751 | 2.405712 | 1.985906 | — | — | — |
| local_datagram_protocol.test | LINK | 0.403615 | 3.171796 | 2.813211 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.412095 | 3.274217 | 2.750019 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.470710 | 3.140078 | 2.864324 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.476644 | 3.196386 | 2.836347 | — | — | — |
| local_stream_protocol.test | LINK | 0.384927 | 3.029527 | 2.673571 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.398512 | 3.056685 | 2.643269 | — | — | — |
| placeholders.test | LINK | 0.085814 | 0.241917 | 0.269668 | — | — | — |
| placeholders_select.test | LINK | 0.086401 | 0.233911 | 0.270240 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.212949 | 0.638961 | 0.836263 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.217166 | 0.674988 | 1.025037 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.222891 | 0.657150 | 0.839432 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.217152 | 0.670239 | 1.015629 | — | — | — |
| posix_descriptor_base.test | LINK | 0.094650 | 0.247270 | 0.280744 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.096818 | 0.232903 | 0.286713 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.393064 | 3.059862 | 2.685517 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.407060 | 3.138280 | 2.707287 | — | — | — |
| prepend.test | RUN | 0.323286 | 2.508516 | 2.126680 | 0.001259 | 0.001702 | 0.001630 |
| prepend_select.test | RUN | 0.321911 | 2.580985 | 2.104722 | 0.001194 | 0.001673 | 0.001320 |
| random_access_file.test | LINK | 0.190769 | 0.571241 | 0.689173 | — | — | — |
| random_access_file_select.test | LINK | 0.202345 | 0.627369 | 0.857004 | — | — | — |
| read.test | RUN | 1.065065 | 15.462690 | 11.943341 | 0.002190 | 0.001899 | 0.002267 |
| read_select.test | RUN | 1.107847 | 15.377223 | 12.176611 | 0.002216 | 0.002028 | 0.002383 |
| read_at.test | RUN | 1.354582 | 21.279895 | 16.190719 | 0.002348 | 0.002663 | 0.002212 |
| read_at_select.test | RUN | 1.359915 | 21.333826 | 16.264193 | 0.002336 | 0.002647 | 0.002389 |
| read_until.test | RUN | 0.756805 | 5.885454 | 4.708183 | 0.001674 | 0.001568 | 0.001802 |
| read_until_select.test | RUN | 0.754518 | 5.941862 | 4.878058 | 0.001699 | 0.001936 | 0.001758 |
| readable_pipe.test | LINK | 0.484729 | 2.509979 | 2.086830 | — | — | — |
| readable_pipe_select.test | LINK | 0.505274 | 2.618813 | 2.214821 | — | — | — |
| recycling_allocator.test | RUN | 0.153643 | 0.371989 | 0.421541 | 0.001495 | 0.001869 | 0.001534 |
| recycling_allocator_select.test | RUN | 0.153124 | 0.382696 | 0.415084 | 0.001410 | 0.001581 | 0.001582 |
| redirect_disposition.test | LINK | 0.627845 | 3.561887 | 3.271095 | — | — | — |
| redirect_disposition_select.test | LINK | 0.636672 | 3.487334 | 3.129837 | — | — | — |
| redirect_error.test | LINK | 0.562731 | 2.945421 | 2.776008 | — | — | — |
| redirect_error_select.test | LINK | 0.566787 | 2.943269 | 2.752564 | — | — | — |
| registered_buffer.test | LINK | 0.159690 | 0.300609 | 0.378081 | — | — | — |
| registered_buffer_select.test | LINK | 0.156376 | 0.298038 | 0.378872 | — | — | — |
| signal_set.test | RUN | 0.454836 | 2.456233 | 1.999702 | 0.001519 | 0.001636 | 0.001672 |
| signal_set_select.test | RUN | 0.470379 | 2.515384 | 2.219169 | 0.001679 | 0.001640 | 0.001591 |
| signal_set_base.test | LINK | 0.127879 | 0.254750 | 0.256682 | — | — | — |
| signal_set_base_select.test | LINK | 0.133436 | 0.246756 | 0.261969 | — | — | — |
| socket_base.test | RUN | 0.564193 | 3.622571 | 2.934249 | 0.001669 | 0.001656 | 0.001790 |
| socket_base_select.test | RUN | 0.574040 | 3.523704 | 2.955290 | 0.001561 | 0.001773 | 0.001715 |
| spawn.test | RUN | 0.948235 | 5.972396 | 5.374790 | 0.001665 | 0.001838 | 0.001913 |
| spawn_select.test | RUN | 0.958950 | 5.930432 | 5.261552 | 0.001513 | 0.001860 | 0.001958 |
| static_thread_pool.test | RUN | 0.279768 | 0.557211 | 0.732291 | 0.001491 | 0.001577 | 0.002799 |
| static_thread_pool_select.test | RUN | 0.290547 | 0.596077 | 0.931559 | 0.001538 | 0.001621 | 0.001651 |
| steady_timer.test | LINK | 0.306104 | 0.661029 | 0.918895 | — | — | — |
| steady_timer_select.test | LINK | 0.306441 | 0.683339 | 0.969871 | — | — | — |
| strand.test | RUN | 0.592581 | 3.354327 | 3.084746 | 0.002392 | 0.002195 | 0.002206 |
| strand_select.test | RUN | 0.600087 | 3.309048 | 3.030740 | 0.002074 | 0.002116 | 0.001888 |
| stream_file.test | LINK | 0.291596 | 0.594939 | 0.717207 | — | — | — |
| stream_file_select.test | LINK | 0.296084 | 0.624999 | 0.871347 | — | — | — |
| streambuf.test | RUN | 0.133007 | 0.444625 | 0.480896 | 0.001162 | 0.001212 | 0.001754 |
| streambuf_select.test | RUN | 0.125449 | 0.366389 | 0.409226 | 0.001143 | 0.001180 | 0.001133 |
| system_timer.test | LINK | 0.391375 | 2.182473 | 1.807419 | — | — | — |
| system_timer_select.test | LINK | 0.399457 | 2.146375 | 1.693938 | — | — | — |
| system_context.test | LINK | 0.193637 | 0.387971 | 0.420540 | — | — | — |
| system_context_select.test | LINK | 0.197228 | 0.437235 | 0.514803 | — | — | — |
| system_executor.test | LINK | 0.246902 | 1.292251 | 0.832487 | — | — | — |
| system_executor_select.test | LINK | 0.251091 | 1.193266 | 0.918113 | — | — | — |
| this_coro.test | LINK | 0.078433 | 0.147709 | 0.170103 | — | — | — |
| this_coro_select.test | LINK | 0.075747 | 0.146985 | 0.169734 | — | — | — |
| thread_pool.test | RUN | 0.290658 | 1.595488 | 1.063839 | 0.002137 | 0.002158 | 0.002116 |
| thread_pool_select.test | RUN | 0.291514 | 1.581779 | 1.164657 | 0.002128 | 0.002318 | 0.002120 |
| time_traits.test | LINK | 0.162035 | 0.306560 | 0.393371 | — | — | — |
| time_traits_select.test | LINK | 0.165998 | 0.300074 | 0.350070 | — | — | — |
| ts_buffer.test | LINK | 0.157932 | 0.332374 | 0.390145 | — | — | — |
| ts_buffer_select.test | LINK | 0.156601 | 0.339946 | 0.402247 | — | — | — |
| ts_executor.test | LINK | 0.221023 | 0.471622 | 0.551572 | — | — | — |
| ts_executor_select.test | LINK | 0.226928 | 0.492792 | 0.657159 | — | — | — |
| ts_internet.test | LINK | 0.239288 | 0.691167 | 0.678324 | — | — | — |
| ts_internet_select.test | LINK | 0.239403 | 0.701586 | 0.689085 | — | — | — |
| ts_io_context.test | LINK | 0.195396 | 0.577466 | 0.466128 | — | — | — |
| ts_io_context_select.test | LINK | 0.207600 | 0.593561 | 0.824126 | — | — | — |
| ts_net.test | LINK | 0.290408 | 0.857735 | 1.323943 | — | — | — |
| ts_net_select.test | LINK | 0.297021 | 0.872345 | 1.366325 | — | — | — |
| ts_netfwd.test | LINK | 0.301295 | 0.857671 | 1.333290 | — | — | — |
| ts_netfwd_select.test | LINK | 0.301299 | 0.871857 | 1.377245 | — | — | — |
| ts_socket.test | LINK | 0.240433 | 0.743442 | 1.039400 | — | — | — |
| ts_socket_select.test | LINK | 0.242795 | 0.762927 | 1.026700 | — | — | — |
| ts_timer.test | LINK | 0.212452 | 0.654864 | 0.884960 | — | — | — |
| ts_timer_select.test | LINK | 0.219927 | 0.672316 | 0.936860 | — | — | — |
| use_awaitable.test | LINK | 0.077859 | 0.251826 | 0.270424 | — | — | — |
| use_awaitable_select.test | LINK | 0.078015 | 0.251530 | 0.256978 | — | — | — |
| wait_traits.test | LINK | 0.077731 | 0.249276 | 0.252576 | — | — | — |
| wait_traits_select.test | LINK | 0.080054 | 0.250959 | 0.264177 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.080017 | 0.221558 | 0.255407 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.079497 | 0.219364 | 0.253416 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.081035 | 0.220856 | 0.262448 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.081778 | 0.224042 | 0.266100 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.080891 | 0.210720 | 0.242738 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.082379 | 0.207443 | 0.272297 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.081249 | 0.211730 | 0.255318 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.080080 | 0.216851 | 0.258789 | — | — | — |
| windows_object_handle.test | LINK | 0.203784 | 0.617134 | 0.683314 | — | — | — |
| windows_object_handle_select.test | LINK | 0.214099 | 0.649093 | 0.854555 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.208770 | 0.641967 | 0.747041 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.225066 | 0.691363 | 0.914577 | — | — | — |
| windows_random_access_handle.test | LINK | 0.200506 | 0.579296 | 0.684451 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.207568 | 0.614698 | 0.861240 | — | — | — |
| windows_stream_handle.test | LINK | 0.195646 | 0.572294 | 0.699288 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.206086 | 0.627322 | 0.837988 | — | — | — |
| writable_pipe.test | LINK | 0.358001 | 2.475028 | 2.135272 | — | — | — |
| writable_pipe_select.test | LINK | 0.400441 | 2.590557 | 2.279021 | — | — | — |
| write.test | RUN | 1.382606 | 12.482871 | 11.991733 | 0.002218 | 0.002272 | 0.002181 |
| write_select.test | RUN | 1.406937 | 12.633231 | 11.987159 | 0.002196 | 0.002225 | 0.002228 |
| write_at.test | RUN | 1.430258 | 18.148615 | 15.358033 | 0.002090 | 0.001961 | 0.002276 |
| write_at_select.test | RUN | 1.452548 | 17.982421 | 15.502357 | 0.002352 | 0.002113 | 0.002338 |
| any_executor.test | RUN | 0.576815 | 5.972185 | 4.657059 | 0.002222 | 0.002034 | 0.002166 |
| blocking.test | RUN | 1.295887 | 7.630134 | 9.727323 | 0.006322 | 0.005752 | 0.006436 |
| blocking_adaptation.test | RUN | 0.634424 | 3.136814 | 4.377810 | 0.003350 | 0.003396 | 0.003734 |
| context_as.test | RUN | 0.398477 | 2.258212 | 1.503178 | 0.001788 | 0.001847 | 0.001628 |
| executor.test | RUN | 0.124092 | 0.210271 | 0.279287 | 0.001360 | 0.001563 | 0.001539 |
| inline_exception_handling.test | RUN | 1.247309 | 6.512411 | 9.623727 | 0.004448 | 0.004198 | 0.004789 |
| invocable_archetype.test | RUN | 0.107937 | 0.216299 | 0.271833 | 0.001519 | 0.001593 | 0.001522 |
| mapping.test | RUN | 1.330967 | 7.093786 | 9.009211 | 0.004513 | 0.004388 | 0.004528 |
| outstanding_work.test | RUN | 0.616781 | 2.981909 | 4.204487 | 0.003317 | 0.003372 | 0.003340 |
| prefer_only.test | RUN | 0.224238 | 1.143885 | 0.928098 | 0.001450 | 0.002220 | 0.001462 |
| relationship.test | RUN | 0.482267 | 2.843903 | 4.220452 | 0.002488 | 0.002323 | 0.003425 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988× | 0.983×, 0.993× | 0.960× |
| clang | 0.988× | 0.977×, 1.000× | 0.971× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001427s | 0.001390s | 0.001384s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001417s | 0.001371s | 0.001393s | byte equality observed |
| any_completion_handler.test | 10 | 0.001110s | 0.001090s | 0.001081s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001115s | 0.001096s | 0.001089s | byte equality observed |
| any_io_executor.test | 6 | 0.001378s | 0.001339s | 0.001340s | byte equality observed |
| any_io_executor_select.test | 6 | 0.001366s | 0.001339s | 0.001278s | byte equality observed |
| append.test | 9 | 0.001072s | 0.001048s | 0.001030s | byte equality observed |
| append_select.test | 9 | 0.001050s | 0.001020s | 0.001024s | byte equality observed |
| as_tuple.test | 10 | 0.001137s | 0.001121s | 0.001112s | byte equality observed |
| as_tuple_select.test | 10 | 0.001075s | 0.001038s | 0.001034s | byte equality observed |
| bind_allocator.test | 1 | 0.001246s | 0.001210s | 0.001242s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001200s | 0.001162s | 0.001099s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000970s | 0.000948s | 0.000960s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000941s | 0.000915s | 0.000928s | byte equality observed |
| bind_executor.test | 1 | 0.001212s | 0.001184s | 0.001205s | byte equality observed |
| bind_executor_select.test | 1 | 0.001145s | 0.001141s | 0.001128s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000930s | 0.000926s | 0.000971s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000902s | 0.000933s | 0.000930s | byte equality observed |
| buffer.test | 10 | 0.000908s | 0.000906s | 0.000918s | byte equality observed |
| buffer_select.test | 10 | 0.000908s | 0.000879s | 0.000896s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001193s | 0.001167s | 0.001212s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001142s | 0.001121s | 0.001133s | byte equality observed |
| buffered_stream.test | 10 | 0.001165s | 0.001157s | 0.001191s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001143s | 0.001121s | 0.001147s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001178s | 0.001149s | 0.001153s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001154s | 0.001145s | 0.001151s | byte equality observed |
| buffers_iterator.test | 10 | 0.000876s | 0.000861s | 0.000881s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000861s | 0.000878s | 0.000863s | byte equality observed |
| cancel_after.test | 1 | 0.001795s | 0.001766s | 0.001726s | byte equality observed |
| cancel_after_select.test | 1 | 0.001678s | 0.001633s | 0.001671s | byte equality observed |
| cancel_at.test | 1 | 0.001985s | 0.001887s | 0.001979s | byte equality observed |
| cancel_at_select.test | 1 | 0.001753s | 0.001739s | 0.001791s | byte equality observed |
| co_composed.test | 10 | 0.000879s | 0.000863s | 0.000915s | byte equality observed |
| co_composed_select.test | 10 | 0.000859s | 0.000851s | 0.000884s | byte equality observed |
| compose.test | 1 | 0.001218s | 0.001230s | 0.001215s | byte equality observed |
| compose_select.test | 1 | 0.001080s | 0.001045s | 0.001071s | byte equality observed |
| composed.test | 1 | 0.001158s | 0.001106s | 0.001178s | byte equality observed |
| composed_select.test | 1 | 0.001071s | 0.001041s | 0.001107s | byte equality observed |
| config.test | 10 | 0.000934s | 0.000924s | 0.000945s | byte equality observed |
| config_select.test | 10 | 0.000956s | 0.000929s | 0.000968s | byte equality observed |
| connect_pipe.test | 10 | 0.000988s | 0.000980s | 0.001001s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000977s | 0.000976s | 0.001007s | byte equality observed |
| consign.test | 10 | 0.000945s | 0.000974s | 0.000955s | byte equality observed |
| consign_select.test | 10 | 0.000913s | 0.000918s | 0.000933s | byte equality observed |
| deadline_timer.test | 1 | 0.001911s | 0.001828s | 0.002031s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001714s | 0.001671s | 0.001716s | byte equality observed |
| deferred.test | 10 | 0.000843s | 0.000832s | 0.000839s | byte equality observed |
| deferred_select.test | 10 | 0.000826s | 0.000829s | 0.000828s | byte equality observed |
| disposition.test | 10 | 0.000877s | 0.000866s | 0.000877s | byte equality observed |
| disposition_select.test | 10 | 0.000872s | 0.000872s | 0.000870s | byte equality observed |
| error.test | 10 | 0.000855s | 0.000869s | 0.000843s | byte equality observed |
| error_select.test | 10 | 0.000856s | 0.000863s | 0.000846s | byte equality observed |
| inline_executor.test | 10 | 0.000870s | 0.000867s | 0.000847s | byte equality observed |
| inline_executor_select.test | 10 | 0.000867s | 0.000866s | 0.000855s | byte equality observed |
| inline_or_executor.test | 10 | 0.000875s | 0.000866s | 0.000843s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000874s | 0.000855s | 0.000839s | byte equality observed |
| io_context.test | 1 | 0.001533s | 0.001489s | 0.001551s | byte equality observed |
| io_context_select.test | 1 | 0.001407s | 0.001371s | 0.001410s | byte equality observed |
| io_context_strand.test | 1 | 0.001880s | 0.001819s | 0.001855s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001404s | 0.001380s | 0.001376s | byte equality observed |
| ip_host_name.test | 10 | 0.000874s | 0.000864s | 0.000882s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000830s | 0.000818s | 0.000827s | byte equality observed |
| ip_icmp.test | 10 | 0.000870s | 0.000871s | 0.000848s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000862s | 0.000878s | 0.000850s | byte equality observed |
| ip_multicast.test | 10 | 0.000938s | 0.000951s | 0.000934s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000913s | 0.000931s | 0.000903s | byte equality observed |
| ip_tcp.test | 10 | 0.001307s | 0.001312s | 0.001300s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001249s | 0.001257s | 0.001226s | byte equality observed |
| ip_udp.test | 10 | 0.000955s | 0.000961s | 0.000921s | byte equality observed |
| ip_udp_select.test | 10 | 0.000941s | 0.000946s | 0.000911s | byte equality observed |
| ip_unicast.test | 10 | 0.000900s | 0.000908s | 0.000896s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000903s | 0.000901s | 0.000897s | byte equality observed |
| ip_v6_only.test | 10 | 0.000916s | 0.000927s | 0.000908s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000908s | 0.000910s | 0.000894s | byte equality observed |
| is_read_buffered.test | 10 | 0.000851s | 0.000833s | 0.000849s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000868s | 0.000870s | 0.000872s | byte equality observed |
| is_write_buffered.test | 10 | 0.000866s | 0.000883s | 0.000873s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000869s | 0.000886s | 0.000918s | byte equality observed |
| prepend.test | 10 | 0.000947s | 0.000954s | 0.000970s | byte equality observed |
| prepend_select.test | 10 | 0.000921s | 0.000959s | 0.000950s | byte equality observed |
| read.test | 10 | 0.001274s | 0.001271s | 0.001321s | byte equality observed |
| read_at.test | 10 | 0.001458s | 0.001515s | 0.001472s | byte equality observed |
| read_at_select.test | 10 | 0.001472s | 0.001552s | 0.001435s | byte equality observed |
| read_select.test | 10 | 0.001293s | 0.001297s | 0.001301s | byte equality observed |
| read_until.test | 10 | 0.001054s | 0.001042s | 0.001066s | byte equality observed |
| read_until_select.test | 10 | 0.001073s | 0.001017s | 0.001060s | byte equality observed |
| recycling_allocator.test | 10 | 0.000886s | 0.000885s | 0.000893s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000919s | 0.000891s | 0.000914s | byte equality observed |
| signal_set.test | 10 | 0.000928s | 0.000911s | 0.000913s | byte equality observed |
| signal_set_select.test | 10 | 0.000947s | 0.000923s | 0.000899s | byte equality observed |
| socket_base.test | 10 | 0.001044s | 0.001032s | 0.001012s | byte equality observed |
| socket_base_select.test | 10 | 0.001016s | 0.000993s | 0.000980s | byte equality observed |
| spawn.test | 10 | 0.001094s | 0.001131s | 0.001105s | byte equality observed |
| spawn_select.test | 10 | 0.001104s | 0.001090s | 0.001076s | byte equality observed |
| static_thread_pool.test | 10 | 0.000913s | 0.000885s | 0.000889s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000904s | 0.000832s | 0.000848s | byte equality observed |
| strand.test | 1 | 0.001553s | 0.001522s | 0.001561s | byte equality observed |
| strand_select.test | 1 | 0.001348s | 0.001331s | 0.001365s | byte equality observed |
| streambuf.test | 10 | 0.000913s | 0.000911s | 0.000933s | byte equality observed |
| streambuf_select.test | 10 | 0.000909s | 0.000888s | 0.000922s | byte equality observed |
| thread_pool.test | 10 | 0.001863s | 0.001870s | 0.001920s | byte equality observed |
| thread_pool_select.test | 10 | 0.001864s | 0.001846s | 0.001871s | byte equality observed |
| write.test | 10 | 0.001328s | 0.001257s | 0.001313s | byte equality observed |
| write_at.test | 10 | 0.001401s | 0.001387s | 0.001392s | byte equality observed |
| write_at_select.test | 10 | 0.001409s | 0.001356s | 0.001377s | byte equality observed |
| write_select.test | 10 | 0.001337s | 0.001274s | 0.001272s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
