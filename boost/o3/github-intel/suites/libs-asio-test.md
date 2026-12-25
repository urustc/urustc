# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.871248 | 4.938742 | 4.318389 | 0.002541 | 0.002203 | 0.002048 |
| any_completion_executor_select.test | RUN | 0.895050 | 4.940929 | 4.570779 | 0.002423 | 0.002135 | 0.002167 |
| any_completion_handler.test | RUN | 0.872040 | 4.352534 | 3.831854 | 0.001600 | 0.001926 | 0.001770 |
| any_completion_handler_select.test | RUN | 0.910837 | 4.485409 | 4.239044 | 0.001619 | 0.001862 | 0.001803 |
| any_io_executor.test | RUN | 0.909828 | 5.235445 | 4.750674 | 0.002014 | 0.002495 | 0.002129 |
| any_io_executor_select.test | RUN | 0.943917 | 5.232331 | 4.963076 | 0.001906 | 0.002294 | 0.002444 |
| append.test | RUN | 0.741290 | 4.106873 | 3.497884 | 0.001741 | 0.001777 | 0.001467 |
| append_select.test | RUN | 0.756130 | 4.230685 | 3.477002 | 0.001447 | 0.001760 | 0.001636 |
| as_tuple.test | RUN | 0.952452 | 4.980456 | 4.824598 | 0.001853 | 0.001918 | 0.001822 |
| as_tuple_select.test | RUN | 0.974441 | 4.898438 | 4.852550 | 0.001734 | 0.001869 | 0.001752 |
| associated_allocator.test | LINK | 0.202276 | 0.439077 | 0.545614 | — | — | — |
| associated_allocator_select.test | LINK | 0.203470 | 0.433564 | 0.534085 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.217300 | 0.480405 | 0.578631 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.215402 | 0.483944 | 0.583990 | — | — | — |
| associated_executor.test | LINK | 0.332715 | 0.835197 | 0.945926 | — | — | — |
| associated_executor_select.test | LINK | 0.329309 | 0.834484 | 0.943258 | — | — | — |
| associated_immediate_executor.test | LINK | 0.293065 | 0.772026 | 0.857339 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.298528 | 0.767484 | 0.865887 | — | — | — |
| associator.test | LINK | 0.155907 | 0.366592 | 0.444846 | — | — | — |
| associator_select.test | LINK | 0.164783 | 0.360874 | 0.460254 | — | — | — |
| awaitable.test | LINK | 0.162976 | 0.361646 | 0.453263 | — | — | — |
| awaitable_select.test | LINK | 0.161235 | 0.361284 | 0.451896 | — | — | — |
| basic_datagram_socket.test | LINK | 0.508798 | 1.126004 | 1.736588 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.511109 | 1.170659 | 1.796499 | — | — | — |
| basic_deadline_timer.test | LINK | 0.606822 | 1.347489 | 1.964248 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.609602 | 1.364231 | 2.026469 | — | — | — |
| basic_file.test | LINK | 0.164755 | 0.366504 | 0.448269 | — | — | — |
| basic_file_select.test | LINK | 0.156627 | 0.360855 | 0.454110 | — | — | — |
| basic_random_access_file.test | LINK | 0.165128 | 0.365388 | 0.438420 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.166837 | 0.357734 | 0.440078 | — | — | — |
| basic_raw_socket.test | LINK | 0.511163 | 1.138037 | 1.724294 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.505970 | 1.164641 | 1.767341 | — | — | — |
| basic_readable_pipe.test | LINK | 0.486548 | 1.093786 | 1.471878 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.517313 | 1.150411 | 1.825600 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.508282 | 1.148481 | 1.727442 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.507921 | 1.157743 | 1.771995 | — | — | — |
| basic_signal_set.test | LINK | 0.477340 | 1.051248 | 1.320007 | — | — | — |
| basic_signal_set_select.test | LINK | 0.485623 | 1.120011 | 1.672634 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.502564 | 1.142387 | 1.723766 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.514214 | 1.165618 | 1.744903 | — | — | — |
| basic_stream_file.test | LINK | 0.162973 | 0.362377 | 0.451983 | — | — | — |
| basic_stream_file_select.test | LINK | 0.165285 | 0.370311 | 0.452598 | — | — | — |
| basic_stream_socket.test | LINK | 0.500253 | 1.138895 | 1.736249 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.506824 | 1.157189 | 1.765575 | — | — | — |
| basic_streambuf.test | LINK | 0.249334 | 0.534985 | 0.672276 | — | — | — |
| basic_streambuf_select.test | LINK | 0.247626 | 0.528739 | 0.678748 | — | — | — |
| basic_waitable_timer.test | LINK | 0.467142 | 1.070215 | 1.633438 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.480677 | 1.094362 | 1.669913 | — | — | — |
| basic_writable_pipe.test | LINK | 0.483158 | 1.087628 | 1.467348 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.499157 | 1.159701 | 1.827797 | — | — | — |
| bind_allocator.test | RUN | 0.799370 | 4.166384 | 3.832305 | 0.002062 | 0.002227 | 0.002044 |
| bind_allocator_select.test | RUN | 0.818157 | 4.292355 | 3.824806 | 0.002115 | 0.001576 | 0.001906 |
| bind_cancellation_slot.test | RUN | 0.812636 | 4.237861 | 3.876815 | 0.001351 | 0.001324 | 0.001292 |
| bind_cancellation_slot_select.test | RUN | 0.822734 | 4.251209 | 3.700488 | 0.001262 | 0.001312 | 0.001233 |
| bind_executor.test | RUN | 0.517300 | 2.747186 | 2.353234 | 0.001912 | 0.002382 | 0.001785 |
| bind_executor_select.test | RUN | 0.524741 | 2.843201 | 2.315702 | 0.001817 | 0.001783 | 0.001707 |
| bind_immediate_executor.test | RUN | 0.383785 | 2.395640 | 1.498356 | 0.001250 | 0.001247 | 0.001218 |
| bind_immediate_executor_select.test | RUN | 0.402069 | 2.279350 | 1.631052 | 0.001267 | 0.001285 | 0.001190 |
| buffer.test | RUN | 0.259685 | 0.969808 | 0.936741 | 0.001165 | 0.001244 | 0.001148 |
| buffer_select.test | RUN | 0.256335 | 0.979429 | 0.921000 | 0.001179 | 0.001218 | 0.001131 |
| buffer_registration.test | LINK | 0.181490 | 0.477559 | 0.539652 | — | — | — |
| buffer_registration_select.test | LINK | 0.182820 | 0.483898 | 0.530608 | — | — | — |
| buffered_read_stream.test | RUN | 0.877795 | 6.514219 | 5.744674 | 0.001462 | 0.002054 | 0.002168 |
| buffered_read_stream_select.test | RUN | 0.898484 | 6.811153 | 5.822528 | 0.001572 | 0.002116 | 0.002084 |
| buffered_stream.test | RUN | 1.550147 | 9.921206 | 9.357613 | 0.002155 | 0.002119 | 0.002130 |
| buffered_stream_select.test | RUN | 1.681922 | 10.012070 | 9.239765 | 0.002111 | 0.002391 | 0.002096 |
| buffered_write_stream.test | RUN | 1.621433 | 8.620856 | 8.242758 | 0.002068 | 0.002182 | 0.002089 |
| buffered_write_stream_select.test | RUN | 1.624606 | 8.717325 | 7.729569 | 0.001833 | 0.002196 | 0.002146 |
| buffers_iterator.test | RUN | 0.417758 | 0.835264 | 1.341025 | 0.001673 | 0.001745 | 0.001571 |
| buffers_iterator_select.test | RUN | 0.419803 | 0.843871 | 1.353522 | 0.001602 | 0.001689 | 0.001629 |
| cancel_after.test | RUN | 1.265174 | 6.794423 | 5.913967 | 0.003440 | 0.003710 | 0.003620 |
| cancel_after_select.test | RUN | 1.286088 | 6.725695 | 5.988290 | 0.003792 | 0.003468 | 0.003706 |
| cancel_at.test | RUN | 1.262524 | 5.693323 | 5.388846 | 0.003476 | 0.003259 | 0.003096 |
| cancel_at_select.test | RUN | 1.213454 | 5.511010 | 5.361689 | 0.003196 | 0.003452 | 0.002933 |
| cancellation_signal.test | LINK | 0.170140 | 0.284749 | 0.353126 | — | — | — |
| cancellation_signal_select.test | LINK | 0.182154 | 0.286035 | 0.348539 | — | — | — |
| cancellation_state.test | LINK | 0.177698 | 0.283516 | 0.350337 | — | — | — |
| cancellation_state_select.test | LINK | 0.215096 | 0.285711 | 0.345415 | — | — | — |
| cancellation_type.test | LINK | 0.164408 | 0.224758 | 0.342437 | — | — | — |
| cancellation_type_select.test | LINK | 0.165561 | 0.227136 | 0.387013 | — | — | — |
| co_composed.test | RUN | 0.166688 | 0.225680 | 0.444066 | 0.001638 | 0.001219 | 0.001617 |
| co_composed_select.test | RUN | 0.163794 | 0.229818 | 0.441034 | 0.001325 | 0.001179 | 0.001508 |
| co_spawn.test | LINK | 0.162674 | 0.226591 | 0.446155 | — | — | — |
| co_spawn_select.test | LINK | 0.163368 | 0.228864 | 0.443518 | — | — | — |
| completion_condition.test | LINK | 0.215114 | 0.425539 | 0.597900 | — | — | — |
| completion_condition_select.test | LINK | 0.210586 | 0.375124 | 0.610035 | — | — | — |
| compose.test | RUN | 1.008357 | 5.258608 | 4.918512 | 0.002097 | 0.002220 | 0.002054 |
| compose_select.test | RUN | 1.020653 | 5.253208 | 4.795308 | 0.002167 | 0.001644 | 0.002090 |
| composed.test | RUN | 1.011149 | 5.207713 | 4.708158 | 0.001794 | 0.001788 | 0.001736 |
| composed_select.test | RUN | 0.965155 | 5.212669 | 4.722058 | 0.001786 | 0.001796 | 0.001680 |
| config.test | RUN | 0.490428 | 3.267458 | 2.050697 | 0.001893 | 0.001772 | 0.001676 |
| config_select.test | RUN | 0.536702 | 3.706215 | 2.476744 | 0.001763 | 0.001747 | 0.001694 |
| connect.test | LINK | 1.803037 | 11.189508 | 10.060119 | — | — | — |
| connect_select.test | LINK | 1.813454 | 11.303534 | 10.069350 | — | — | — |
| connect_pipe.test | RUN | 0.873099 | 4.270799 | 3.790167 | 0.001837 | 0.001906 | 0.001725 |
| connect_pipe_select.test | RUN | 0.892059 | 4.486586 | 4.126144 | 0.001766 | 0.001838 | 0.001770 |
| consign.test | RUN | 0.737989 | 4.125656 | 3.556677 | 0.001783 | 0.001918 | 0.001749 |
| consign_select.test | RUN | 0.737977 | 4.273442 | 3.571410 | 0.001703 | 0.001797 | 0.001676 |
| coroutine.test | LINK | 0.176257 | 0.421306 | 0.520758 | — | — | — |
| coroutine_select.test | LINK | 0.177098 | 0.438089 | 0.498821 | — | — | — |
| deadline_timer.test | RUN | 1.070229 | 5.407148 | 4.922909 | 0.003090 | 0.002845 | 0.003381 |
| deadline_timer_select.test | RUN | 1.096703 | 5.384189 | 4.982437 | 0.003016 | 0.003120 | 0.002659 |
| deferred.test | RUN | 0.178636 | 0.403365 | 0.501633 | 0.001740 | 0.001709 | 0.001659 |
| deferred_select.test | RUN | 0.183787 | 0.388734 | 0.491400 | 0.001583 | 0.001689 | 0.001580 |
| detached.test | LINK | 0.204083 | 0.435822 | 0.556951 | — | — | — |
| detached_select.test | LINK | 0.208416 | 0.446685 | 0.538965 | — | — | — |
| disposition.test | RUN | 0.216282 | 1.036438 | 0.996858 | 0.001232 | 0.001742 | 0.001577 |
| disposition_select.test | RUN | 0.231411 | 1.025732 | 0.981643 | 0.001293 | 0.001727 | 0.001749 |
| error.test | RUN | 0.160686 | 1.010555 | 0.925549 | 0.001254 | 0.001710 | 0.001703 |
| error_select.test | RUN | 0.159447 | 1.004253 | 0.891551 | 0.001252 | 0.001754 | 0.001702 |
| file_base.test | LINK | 0.202140 | 0.838187 | 0.918604 | — | — | — |
| file_base_select.test | LINK | 0.194853 | 0.827870 | 0.880418 | — | — | — |
| fwd_first.test | LINK | 0.451686 | 1.149341 | 1.718210 | — | — | — |
| fwd_last.test | LINK | 0.462011 | 1.090610 | 1.689211 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.169857 | 0.446730 | 0.619294 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.172642 | 0.451590 | 0.626844 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.748391 | 3.979484 | 3.283370 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.751889 | 4.123110 | 3.309852 | — | — | — |
| generic_raw_protocol.test | LINK | 0.742339 | 3.984040 | 3.284768 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.744939 | 4.087272 | 3.306334 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.649262 | 3.367044 | 2.823976 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.647145 | 3.390298 | 2.863463 | — | — | — |
| generic_stream_protocol.test | LINK | 0.687041 | 3.618151 | 3.020746 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.689259 | 3.683005 | 3.069091 | — | — | — |
| high_resolution_timer.test | LINK | 0.288380 | 0.665616 | 0.946313 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.298237 | 0.688194 | 0.986736 | — | — | — |
| immediate.test | LINK | 0.200405 | 0.507071 | 0.575034 | — | — | — |
| immediate_select.test | LINK | 0.200713 | 0.510746 | 0.587634 | — | — | — |
| inline_executor.test | RUN | 0.246194 | 0.798391 | 0.862935 | 0.001237 | 0.001275 | 0.001206 |
| inline_executor_select.test | RUN | 0.248213 | 0.792628 | 0.874604 | 0.001214 | 0.001220 | 0.001206 |
| inline_or_executor.test | RUN | 0.418464 | 2.357213 | 1.651550 | 0.001231 | 0.001286 | 0.001156 |
| inline_or_executor_select.test | RUN | 0.427382 | 2.405199 | 1.860708 | 0.001273 | 0.001243 | 0.001204 |
| io_context.test | RUN | 0.627794 | 3.581505 | 2.927402 | 0.002214 | 0.002089 | 0.002078 |
| io_context_select.test | RUN | 0.622365 | 3.523180 | 2.962493 | 0.002130 | 0.002211 | 0.002186 |
| io_context_strand.test | RUN | 0.559797 | 4.321845 | 2.557529 | 0.002205 | 0.002574 | 0.002038 |
| io_context_strand_select.test | RUN | 0.562000 | 4.351076 | 2.579455 | 0.002025 | 0.002048 | 0.002421 |
| ip_address.test | LINK | 0.202618 | 1.128535 | 0.786173 | — | — | — |
| ip_address_select.test | LINK | 0.211011 | 1.118372 | 0.788208 | — | — | — |
| ip_address_v4.test | LINK | 0.211833 | 1.210220 | 0.840965 | — | — | — |
| ip_address_v4_select.test | LINK | 0.210567 | 1.203954 | 0.842473 | — | — | — |
| ip_address_v6.test | LINK | 0.267830 | 1.544783 | 1.024770 | — | — | — |
| ip_address_v6_select.test | LINK | 0.267743 | 1.535616 | 1.033000 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.179898 | 0.467314 | 0.664684 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.179187 | 0.473336 | 0.670722 | — | — | — |
| ip_basic_resolver.test | LINK | 0.291591 | 0.674617 | 0.982654 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.291626 | 0.704960 | 1.017196 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.097395 | 0.220587 | 0.277777 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.099304 | 0.222392 | 0.272959 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.174902 | 0.460199 | 0.650790 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.176699 | 0.455871 | 0.651321 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.171456 | 0.461376 | 0.632207 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.171129 | 0.434978 | 0.622968 | — | — | — |
| ip_host_name.test | RUN | 0.182188 | 0.592516 | 0.712163 | 0.001179 | 0.001081 | 0.001655 |
| ip_host_name_select.test | RUN | 0.183209 | 0.588346 | 0.761195 | 0.001214 | 0.001143 | 0.001157 |
| ip_icmp.test | RUN | 0.923135 | 6.489043 | 7.138742 | 0.001222 | 0.002098 | 0.001658 |
| ip_icmp_select.test | RUN | 0.905179 | 7.086357 | 7.017165 | 0.001221 | 0.001644 | 0.001636 |
| ip_multicast.test | RUN | 0.534450 | 4.481268 | 4.115830 | 0.001323 | 0.001910 | 0.001746 |
| ip_multicast_select.test | RUN | 0.540202 | 4.407602 | 4.091843 | 0.001315 | 0.001818 | 0.001553 |
| ip_resolver_query_base.test | LINK | 0.114199 | 0.405411 | 0.478865 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.113062 | 0.396394 | 0.481153 | — | — | — |
| ip_tcp.test | RUN | 1.363975 | 13.018791 | 10.992593 | 0.001664 | 0.002412 | 0.002353 |
| ip_tcp_select.test | RUN | 1.375489 | 13.486173 | 10.666747 | 0.001647 | 0.002314 | 0.002152 |
| ip_udp.test | RUN | 0.976153 | 9.206152 | 7.640694 | 0.001302 | 0.001939 | 0.001610 |
| ip_udp_select.test | RUN | 0.977766 | 9.411537 | 7.448919 | 0.001984 | 0.001840 | 0.001845 |
| ip_unicast.test | RUN | 0.479864 | 4.045844 | 3.646712 | 0.001274 | 0.001893 | 0.001736 |
| ip_unicast_select.test | RUN | 0.488598 | 4.124096 | 3.607832 | 0.001288 | 0.001822 | 0.001639 |
| ip_v6_only.test | RUN | 0.496095 | 4.206168 | 3.699003 | 0.001279 | 0.001858 | 0.001827 |
| ip_v6_only_select.test | RUN | 0.511983 | 4.318241 | 3.690544 | 0.001779 | 0.001669 | 0.001714 |
| is_read_buffered.test | RUN | 0.346661 | 1.291530 | 2.021614 | 0.001221 | 0.001723 | 0.001732 |
| is_read_buffered_select.test | RUN | 0.349865 | 1.321682 | 2.064415 | 0.001194 | 0.001724 | 0.001449 |
| is_write_buffered.test | RUN | 0.376263 | 1.294569 | 1.996889 | 0.001640 | 0.001600 | 0.001496 |
| is_write_buffered_select.test | RUN | 0.481278 | 1.321963 | 2.049922 | 0.001642 | 0.001712 | 0.001594 |
| local_basic_endpoint.test | LINK | 0.284929 | 0.727115 | 1.090056 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.284236 | 0.727613 | 1.092322 | — | — | — |
| local_connect_pair.test | LINK | 0.723443 | 4.052821 | 3.464359 | — | — | — |
| local_connect_pair_select.test | LINK | 0.748357 | 4.059524 | 3.432001 | — | — | — |
| local_datagram_protocol.test | LINK | 0.995717 | 5.332198 | 4.740865 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.004968 | 5.353788 | 4.648560 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.021832 | 5.187865 | 4.733132 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.004487 | 5.311948 | 4.711216 | — | — | — |
| local_stream_protocol.test | LINK | 0.938691 | 5.001975 | 4.512112 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.952984 | 5.061345 | 4.488635 | — | — | — |
| placeholders.test | LINK | 0.177503 | 0.397462 | 0.490840 | — | — | — |
| placeholders_select.test | LINK | 0.177148 | 0.399680 | 0.494115 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.485468 | 1.090990 | 1.498628 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.495221 | 1.130619 | 1.855368 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.478005 | 1.092872 | 1.494300 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.503456 | 1.154348 | 1.852286 | — | — | — |
| posix_descriptor_base.test | LINK | 0.194682 | 0.411340 | 0.498156 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.193550 | 0.410028 | 0.489230 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.961806 | 5.025219 | 4.436548 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.972141 | 5.163898 | 4.635016 | — | — | — |
| prepend.test | RUN | 0.733582 | 4.099595 | 3.510139 | 0.001792 | 0.001787 | 0.001791 |
| prepend_select.test | RUN | 0.749496 | 4.175061 | 3.498566 | 0.001637 | 0.001754 | 0.001502 |
| random_access_file.test | LINK | 0.435309 | 0.997334 | 1.179438 | — | — | — |
| random_access_file_select.test | LINK | 0.450957 | 1.040470 | 1.564975 | — | — | — |
| read.test | RUN | 3.912107 | 25.940404 | 20.661784 | 0.002569 | 0.002520 | 0.002399 |
| read_select.test | RUN | 3.929796 | 26.028258 | 21.197986 | 0.002559 | 0.002376 | 0.002289 |
| read_at.test | RUN | 3.786922 | 35.359746 | 28.489546 | 0.003012 | 0.003216 | 0.002791 |
| read_at_select.test | RUN | 3.810540 | 34.715879 | 29.026372 | 0.003168 | 0.003192 | 0.002578 |
| read_until.test | RUN | 1.598548 | 10.006428 | 7.669300 | 0.001724 | 0.002114 | 0.001890 |
| read_until_select.test | RUN | 1.648179 | 10.106805 | 8.023797 | 0.001964 | 0.001952 | 0.001882 |
| readable_pipe.test | LINK | 0.784072 | 4.181361 | 3.492841 | — | — | — |
| readable_pipe_select.test | LINK | 0.808752 | 4.415356 | 3.790033 | — | — | — |
| recycling_allocator.test | RUN | 0.237929 | 0.606203 | 0.719359 | 0.001548 | 0.001702 | 0.001533 |
| recycling_allocator_select.test | RUN | 0.235764 | 0.608573 | 0.758560 | 0.001634 | 0.001686 | 0.001656 |
| redirect_disposition.test | LINK | 1.012208 | 5.795332 | 5.344524 | — | — | — |
| redirect_disposition_select.test | LINK | 1.019932 | 5.797434 | 5.364143 | — | — | — |
| redirect_error.test | LINK | 0.925008 | 4.852087 | 4.682936 | — | — | — |
| redirect_error_select.test | LINK | 0.930055 | 4.862242 | 4.701308 | — | — | — |
| registered_buffer.test | LINK | 0.234810 | 0.507261 | 0.693194 | — | — | — |
| registered_buffer_select.test | LINK | 0.235709 | 0.505925 | 0.663255 | — | — | — |
| signal_set.test | RUN | 0.752549 | 4.069243 | 3.299697 | 0.001550 | 0.001678 | 0.001679 |
| signal_set_select.test | RUN | 0.771705 | 4.235577 | 3.628993 | 0.001752 | 0.001705 | 0.001716 |
| signal_set_base.test | LINK | 0.188344 | 0.399175 | 0.486712 | — | — | — |
| signal_set_base_select.test | LINK | 0.188228 | 0.392711 | 0.495780 | — | — | — |
| socket_base.test | RUN | 0.975287 | 6.063417 | 5.104985 | 0.002138 | 0.001942 | 0.001880 |
| socket_base_select.test | RUN | 0.987151 | 5.894846 | 5.086232 | 0.001738 | 0.001898 | 0.001750 |
| spawn.test | RUN | 1.576328 | 9.679476 | 8.597277 | 0.001880 | 0.002072 | 0.002010 |
| spawn_select.test | RUN | 1.593318 | 9.694844 | 8.459652 | 0.001942 | 0.002050 | 0.001926 |
| static_thread_pool.test | RUN | 0.427009 | 0.945861 | 1.155125 | 0.001628 | 0.001750 | 0.001549 |
| static_thread_pool_select.test | RUN | 0.454524 | 1.025002 | 1.571140 | 0.001445 | 0.001692 | 0.001634 |
| steady_timer.test | LINK | 0.476992 | 1.069563 | 1.681705 | — | — | — |
| steady_timer_select.test | LINK | 0.476243 | 1.111897 | 1.694109 | — | — | — |
| strand.test | RUN | 1.020401 | 5.542541 | 5.187260 | 0.002302 | 0.002472 | 0.002590 |
| strand_select.test | RUN | 1.033539 | 5.478416 | 4.890751 | 0.001967 | 0.002660 | 0.001914 |
| stream_file.test | LINK | 0.436887 | 0.978350 | 1.188784 | — | — | — |
| stream_file_select.test | LINK | 0.454371 | 1.031950 | 1.569411 | — | — | — |
| streambuf.test | RUN | 0.266728 | 0.818384 | 0.866978 | 0.001210 | 0.001650 | 0.001640 |
| streambuf_select.test | RUN | 0.237827 | 0.574292 | 0.852879 | 0.001232 | 0.001227 | 0.001652 |
| system_timer.test | LINK | 0.593410 | 3.409533 | 3.436437 | — | — | — |
| system_timer_select.test | LINK | 0.607478 | 3.266444 | 3.110449 | — | — | — |
| system_context.test | LINK | 0.260693 | 0.588768 | 0.698637 | — | — | — |
| system_context_select.test | LINK | 0.274350 | 0.631466 | 0.895159 | — | — | — |
| system_executor.test | LINK | 0.355504 | 1.917543 | 1.339127 | — | — | — |
| system_executor_select.test | LINK | 0.360861 | 1.855077 | 1.533034 | — | — | — |
| this_coro.test | LINK | 0.097106 | 0.224824 | 0.273953 | — | — | — |
| this_coro_select.test | LINK | 0.099185 | 0.226864 | 0.279033 | — | — | — |
| thread_pool.test | RUN | 0.422837 | 3.038523 | 1.737107 | 0.002323 | 0.002616 | 0.002944 |
| thread_pool_select.test | RUN | 0.429735 | 3.457908 | 1.978151 | 0.002352 | 0.002977 | 0.003273 |
| time_traits.test | LINK | 0.222498 | 0.780198 | 0.864789 | — | — | — |
| time_traits_select.test | LINK | 0.219278 | 0.776072 | 0.622583 | — | — | — |
| ts_buffer.test | LINK | 0.219969 | 0.861142 | 1.006134 | — | — | — |
| ts_buffer_select.test | LINK | 0.217589 | 0.853006 | 1.000974 | — | — | — |
| ts_executor.test | LINK | 0.302435 | 1.156195 | 1.521504 | — | — | — |
| ts_executor_select.test | LINK | 0.317122 | 1.234378 | 1.937467 | — | — | — |
| ts_internet.test | LINK | 0.331551 | 1.271844 | 1.999082 | — | — | — |
| ts_internet_select.test | LINK | 0.339513 | 1.315063 | 1.992429 | — | — | — |
| ts_io_context.test | LINK | 0.265883 | 0.965041 | 1.171743 | — | — | — |
| ts_io_context_select.test | LINK | 0.278912 | 1.042265 | 1.539385 | — | — | — |
| ts_net.test | LINK | 0.398904 | 1.528010 | 2.400681 | — | — | — |
| ts_net_select.test | LINK | 0.406821 | 1.578363 | 2.479015 | — | — | — |
| ts_netfwd.test | LINK | 0.398241 | 1.520448 | 2.437111 | — | — | — |
| ts_netfwd_select.test | LINK | 0.408081 | 1.584490 | 2.454380 | — | — | — |
| ts_socket.test | LINK | 0.328698 | 1.213942 | 1.868751 | — | — | — |
| ts_socket_select.test | LINK | 0.336372 | 1.243701 | 1.926316 | — | — | — |
| ts_timer.test | LINK | 0.290908 | 1.071271 | 1.651062 | — | — | — |
| ts_timer_select.test | LINK | 0.300047 | 1.111961 | 1.661272 | — | — | — |
| use_awaitable.test | LINK | 0.098517 | 0.370600 | 0.459781 | — | — | — |
| use_awaitable_select.test | LINK | 0.100088 | 0.360899 | 0.454741 | — | — | — |
| wait_traits.test | LINK | 0.097381 | 0.365436 | 0.458113 | — | — | — |
| wait_traits_select.test | LINK | 0.100571 | 0.367992 | 0.450741 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.099420 | 0.361367 | 0.448700 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.099060 | 0.362364 | 0.463884 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.100053 | 0.361624 | 0.463967 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.096932 | 0.358425 | 0.445861 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.100135 | 0.361862 | 0.443780 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.138622 | 0.366798 | 0.460035 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.158556 | 0.366958 | 0.462642 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.161055 | 0.357408 | 0.436373 | — | — | — |
| windows_object_handle.test | LINK | 0.436678 | 0.982458 | 1.185656 | — | — | — |
| windows_object_handle_select.test | LINK | 0.455882 | 1.040331 | 1.539274 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.460985 | 1.038402 | 1.309324 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.479168 | 1.094505 | 1.658907 | — | — | — |
| windows_random_access_handle.test | LINK | 0.437466 | 0.989348 | 1.189997 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.458724 | 1.052997 | 1.547366 | — | — | — |
| windows_stream_handle.test | LINK | 0.446867 | 0.977662 | 1.176846 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.464618 | 1.074561 | 1.540228 | — | — | — |
| writable_pipe.test | LINK | 0.787138 | 4.124589 | 3.679252 | — | — | — |
| writable_pipe_select.test | LINK | 0.824304 | 4.336263 | 3.885610 | — | — | — |
| write.test | RUN | 3.792174 | 21.470171 | 20.547574 | 0.002826 | 0.002313 | 0.002350 |
| write_select.test | RUN | 3.850722 | 21.490657 | 20.887551 | 0.002592 | 0.002456 | 0.002421 |
| write_at.test | RUN | 3.700297 | 29.749385 | 26.451988 | 0.002853 | 0.002472 | 0.002639 |
| write_at_select.test | RUN | 3.766284 | 29.625941 | 26.602439 | 0.003516 | 0.002711 | 0.002694 |
| any_executor.test | RUN | 1.239693 | 9.735197 | 8.908859 | 0.002172 | 0.002360 | 0.002426 |
| blocking.test | RUN | 2.500699 | 12.317793 | 17.287943 | 0.005325 | 0.005141 | 0.005363 |
| blocking_adaptation.test | RUN | 1.201477 | 5.384014 | 7.797880 | 0.003195 | 0.003260 | 0.003108 |
| context_as.test | RUN | 0.661665 | 3.687454 | 2.529604 | 0.001804 | 0.001884 | 0.001828 |
| executor.test | RUN | 0.168845 | 0.369543 | 0.471475 | 0.001033 | 0.001672 | 0.001654 |
| inline_exception_handling.test | RUN | 2.479188 | 11.801095 | 16.240137 | 0.003294 | 0.003320 | 0.003354 |
| invocable_archetype.test | RUN | 0.161874 | 0.375476 | 0.455261 | 0.001891 | 0.001710 | 0.001659 |
| mapping.test | RUN | 2.153950 | 11.118370 | 16.687181 | 0.003373 | 0.003468 | 0.004098 |
| outstanding_work.test | RUN | 1.132160 | 5.038521 | 7.513219 | 0.003229 | 0.002941 | 0.003291 |
| prefer_only.test | RUN | 0.385580 | 2.038916 | 1.695806 | 0.001687 | 0.001576 | 0.001663 |
| relationship.test | RUN | 0.970332 | 5.070115 | 7.236820 | 0.002052 | 0.003243 | 0.002073 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.995×, 1.007× | 1.003× |
| clang | 0.993× | 0.991×, 0.994× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 4 | 0.001627s | 0.001649s | 0.001677s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001623s | 0.001630s | 0.001657s | byte equality observed |
| any_completion_handler.test | 10 | 0.001312s | 0.001323s | 0.001335s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001315s | 0.001313s | 0.001330s | byte equality observed |
| any_io_executor.test | 4 | 0.001606s | 0.001653s | 0.001636s | byte equality observed |
| any_io_executor_select.test | 3 | 0.001619s | 0.001650s | 0.001659s | byte equality observed |
| append.test | 9 | 0.001277s | 0.001282s | 0.001284s | byte equality observed |
| append_select.test | 10 | 0.001254s | 0.001244s | 0.001255s | byte equality observed |
| as_tuple.test | 9 | 0.001345s | 0.001338s | 0.001328s | byte equality observed |
| as_tuple_select.test | 9 | 0.001299s | 0.001278s | 0.001293s | byte equality observed |
| bind_allocator.test | 1 | 0.001690s | 0.001691s | 0.001624s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001465s | 0.001485s | 0.001482s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001066s | 0.001080s | 0.001051s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000996s | 0.000998s | 0.000986s | byte equality observed |
| bind_executor.test | 1 | 0.001601s | 0.001598s | 0.001569s | byte equality observed |
| bind_executor_select.test | 1 | 0.001718s | 0.001678s | 0.001664s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001146s | 0.001153s | 0.001113s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001096s | 0.001075s | 0.001111s | byte equality observed |
| buffer.test | 10 | 0.001067s | 0.001023s | 0.001031s | byte equality observed |
| buffer_select.test | 10 | 0.000993s | 0.001002s | 0.001022s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001277s | 0.001292s | 0.001268s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001267s | 0.001253s | 0.001260s | byte equality observed |
| buffered_stream.test | 10 | 0.001235s | 0.001265s | 0.001221s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001242s | 0.001252s | 0.001279s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001292s | 0.001272s | 0.001273s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001229s | 0.001230s | 0.001226s | byte equality observed |
| buffers_iterator.test | 10 | 0.001014s | 0.000975s | 0.000997s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000957s | 0.000938s | 0.001009s | byte equality observed |
| cancel_after.test | 1 | 0.003299s | 0.003175s | 0.003140s | byte equality observed |
| cancel_after_select.test | 1 | 0.002814s | 0.002882s | 0.002746s | byte equality observed |
| cancel_at.test | 1 | 0.003314s | 0.003461s | 0.003168s | byte equality observed |
| cancel_at_select.test | 1 | 0.003285s | 0.003345s | 0.003242s | byte equality observed |
| co_composed.test | 10 | 0.001079s | 0.001062s | 0.001122s | byte equality observed |
| co_composed_select.test | 10 | 0.001011s | 0.001012s | 0.000994s | byte equality observed |
| compose.test | 1 | 0.001659s | 0.001566s | 0.001567s | byte equality observed |
| compose_select.test | 1 | 0.001361s | 0.001439s | 0.001331s | byte equality observed |
| composed.test | 1 | 0.001796s | 0.001811s | 0.001799s | byte equality observed |
| composed_select.test | 1 | 0.001538s | 0.001547s | 0.001546s | byte equality observed |
| config.test | 10 | 0.001097s | 0.001180s | 0.001151s | byte equality observed |
| config_select.test | 10 | 0.001109s | 0.001082s | 0.001089s | byte equality observed |
| connect_pipe.test | 10 | 0.001089s | 0.001075s | 0.001105s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001078s | 0.001144s | 0.001049s | byte equality observed |
| consign.test | 10 | 0.001085s | 0.001081s | 0.001085s | byte equality observed |
| consign_select.test | 10 | 0.001021s | 0.001011s | 0.001058s | byte equality observed |
| deadline_timer.test | 1 | 0.002262s | 0.002279s | 0.002267s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002076s | 0.002070s | 0.002038s | byte equality observed |
| deferred.test | 10 | 0.000996s | 0.000984s | 0.000968s | byte equality observed |
| deferred_select.test | 10 | 0.000881s | 0.000886s | 0.000903s | byte equality observed |
| disposition.test | 10 | 0.000948s | 0.000944s | 0.000958s | byte equality observed |
| disposition_select.test | 10 | 0.000945s | 0.000934s | 0.000952s | byte equality observed |
| error.test | 10 | 0.000926s | 0.000922s | 0.000917s | byte equality observed |
| error_select.test | 10 | 0.000925s | 0.000909s | 0.000916s | byte equality observed |
| inline_executor.test | 10 | 0.000936s | 0.000916s | 0.000927s | byte equality observed |
| inline_executor_select.test | 10 | 0.000931s | 0.000919s | 0.000934s | byte equality observed |
| inline_or_executor.test | 10 | 0.000946s | 0.000951s | 0.000932s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000940s | 0.000946s | 0.000932s | byte equality observed |
| io_context.test | 1 | 0.001854s | 0.001831s | 0.001854s | byte equality observed |
| io_context_select.test | 1 | 0.002045s | 0.002163s | 0.002136s | byte equality observed |
| io_context_strand.test | 1 | 0.002175s | 0.002163s | 0.002102s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001884s | 0.002028s | 0.001933s | byte equality observed |
| ip_host_name.test | 10 | 0.000981s | 0.000984s | 0.000978s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000905s | 0.000900s | 0.000937s | byte equality observed |
| ip_icmp.test | 10 | 0.000937s | 0.000938s | 0.000939s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000930s | 0.000950s | 0.000905s | byte equality observed |
| ip_multicast.test | 10 | 0.001019s | 0.001027s | 0.000998s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000999s | 0.001003s | 0.000974s | byte equality observed |
| ip_tcp.test | 9 | 0.001311s | 0.001296s | 0.001301s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001249s | 0.001272s | 0.001252s | byte equality observed |
| ip_udp.test | 10 | 0.001029s | 0.001048s | 0.001006s | byte equality observed |
| ip_udp_select.test | 10 | 0.001014s | 0.001036s | 0.000996s | byte equality observed |
| ip_unicast.test | 10 | 0.000987s | 0.000994s | 0.000971s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000970s | 0.000984s | 0.000951s | byte equality observed |
| ip_v6_only.test | 10 | 0.000993s | 0.000971s | 0.000983s | byte equality observed |
| ip_v6_only_select.test | 6 | 0.000949s | 0.000977s | 0.000976s | byte equality observed |
| is_read_buffered.test | 10 | 0.000897s | 0.000904s | 0.000908s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000910s | 0.000908s | 0.000925s | byte equality observed |
| is_write_buffered.test | 10 | 0.000907s | 0.000903s | 0.000899s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000902s | 0.000891s | 0.000883s | byte equality observed |
| prepend.test | 10 | 0.000959s | 0.001084s | 0.000989s | byte equality observed |
| prepend_select.test | 10 | 0.000958s | 0.001083s | 0.000958s | byte equality observed |
| read.test | 10 | 0.001405s | 0.001478s | 0.001324s | byte equality observed |
| read_at.test | 10 | 0.001830s | 0.001933s | 0.001651s | byte equality observed |
| read_at_select.test | 9 | 0.001864s | 0.001896s | 0.001631s | byte equality observed |
| read_select.test | 10 | 0.001512s | 0.001480s | 0.001399s | byte equality observed |
| read_until.test | 10 | 0.001207s | 0.001166s | 0.001170s | byte equality observed |
| read_until_select.test | 10 | 0.001207s | 0.001187s | 0.001209s | byte equality observed |
| recycling_allocator.test | 10 | 0.001013s | 0.000994s | 0.000999s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000984s | 0.000978s | 0.001035s | byte equality observed |
| signal_set.test | 10 | 0.001036s | 0.001036s | 0.001038s | byte equality observed |
| signal_set_select.test | 10 | 0.001013s | 0.001025s | 0.001013s | byte equality observed |
| socket_base.test | 10 | 0.001092s | 0.001105s | 0.001123s | byte equality observed |
| socket_base_select.test | 10 | 0.001106s | 0.001158s | 0.001092s | byte equality observed |
| spawn.test | 10 | 0.001184s | 0.001180s | 0.001209s | byte equality observed |
| spawn_select.test | 10 | 0.001194s | 0.001226s | 0.001183s | byte equality observed |
| static_thread_pool.test | 10 | 0.001015s | 0.000971s | 0.000973s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000912s | 0.000924s | 0.000969s | byte equality observed |
| strand.test | 1 | 0.001853s | 0.001918s | 0.001917s | byte equality observed |
| strand_select.test | 1 | 0.001609s | 0.001593s | 0.001753s | byte equality observed |
| streambuf.test | 10 | 0.001035s | 0.001050s | 0.001065s | byte equality observed |
| streambuf_select.test | 10 | 0.001039s | 0.001077s | 0.001026s | byte equality observed |
| thread_pool.test | 9 | 0.002326s | 0.002317s | 0.002257s | byte equality observed |
| thread_pool_select.test | 8 | 0.002284s | 0.002278s | 0.002272s | byte equality observed |
| write.test | 10 | 0.001556s | 0.001490s | 0.001445s | byte equality observed |
| write_at.test | 10 | 0.001740s | 0.001654s | 0.001635s | byte equality observed |
| write_at_select.test | 10 | 0.001649s | 0.001688s | 0.001608s | byte equality observed |
| write_select.test | 10 | 0.001559s | 0.001498s | 0.001543s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
