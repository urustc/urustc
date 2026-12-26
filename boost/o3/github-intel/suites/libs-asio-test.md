# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.846705 | 4.723903 | 4.080921 | 0.002691 | 0.002602 | 0.002755 |
| any_completion_executor_select.test | RUN | 0.876150 | 4.734006 | 4.294614 | 0.002541 | 0.002240 | 0.002552 |
| any_completion_handler.test | RUN | 0.841356 | 4.295134 | 3.708932 | 0.001951 | 0.002011 | 0.001850 |
| any_completion_handler_select.test | RUN | 0.864032 | 4.395853 | 3.949527 | 0.001676 | 0.001996 | 0.001788 |
| any_io_executor.test | RUN | 0.896092 | 5.059195 | 4.389765 | 0.001923 | 0.002563 | 0.002165 |
| any_io_executor_select.test | RUN | 0.917019 | 5.028681 | 4.622442 | 0.002060 | 0.002591 | 0.002146 |
| append.test | RUN | 0.726593 | 4.047155 | 3.311059 | 0.001848 | 0.001908 | 0.001803 |
| append_select.test | RUN | 0.737924 | 4.070644 | 3.303518 | 0.001536 | 0.001825 | 0.001655 |
| as_tuple.test | RUN | 0.941559 | 4.847864 | 4.597676 | 0.001978 | 0.001744 | 0.001864 |
| as_tuple_select.test | RUN | 0.947836 | 4.778993 | 4.588421 | 0.001674 | 0.001850 | 0.001788 |
| associated_allocator.test | LINK | 0.189767 | 0.409528 | 0.490863 | — | — | — |
| associated_allocator_select.test | LINK | 0.190168 | 0.406678 | 0.486836 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.203861 | 0.442618 | 0.548981 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.205606 | 0.440192 | 0.552826 | — | — | — |
| associated_executor.test | LINK | 0.301348 | 0.772561 | 0.864428 | — | — | — |
| associated_executor_select.test | LINK | 0.299091 | 0.766997 | 0.881518 | — | — | — |
| associated_immediate_executor.test | LINK | 0.276756 | 0.720090 | 0.829618 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.278317 | 0.710542 | 0.774418 | — | — | — |
| associator.test | LINK | 0.152309 | 0.343542 | 0.410861 | — | — | — |
| associator_select.test | LINK | 0.154747 | 0.333930 | 0.400190 | — | — | — |
| awaitable.test | LINK | 0.155508 | 0.341658 | 0.403552 | — | — | — |
| awaitable_select.test | LINK | 0.157778 | 0.341102 | 0.401219 | — | — | — |
| basic_datagram_socket.test | LINK | 0.472200 | 0.884245 | 1.503149 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.488583 | 1.101533 | 1.561343 | — | — | — |
| basic_deadline_timer.test | LINK | 0.569772 | 1.258438 | 1.740826 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.591506 | 1.282604 | 1.766118 | — | — | — |
| basic_file.test | LINK | 0.155951 | 0.330117 | 0.389917 | — | — | — |
| basic_file_select.test | LINK | 0.155520 | 0.335510 | 0.392072 | — | — | — |
| basic_random_access_file.test | LINK | 0.155595 | 0.335066 | 0.403441 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.157943 | 0.330644 | 0.409102 | — | — | — |
| basic_raw_socket.test | LINK | 0.477563 | 1.072395 | 1.507580 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.486783 | 1.110848 | 1.565032 | — | — | — |
| basic_readable_pipe.test | LINK | 0.458391 | 1.017069 | 1.317714 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.474216 | 1.091435 | 1.600311 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.474630 | 1.064005 | 1.498048 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.480640 | 1.090760 | 1.554195 | — | — | — |
| basic_signal_set.test | LINK | 0.440006 | 0.989965 | 1.207255 | — | — | — |
| basic_signal_set_select.test | LINK | 0.456902 | 1.055901 | 1.488409 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.488922 | 1.064681 | 1.510743 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.483424 | 1.094068 | 1.554305 | — | — | — |
| basic_stream_file.test | LINK | 0.152210 | 0.349567 | 0.413797 | — | — | — |
| basic_stream_file_select.test | LINK | 0.162841 | 0.340721 | 0.409322 | — | — | — |
| basic_stream_socket.test | LINK | 0.482445 | 1.073092 | 1.516471 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.481415 | 1.099094 | 1.539024 | — | — | — |
| basic_streambuf.test | LINK | 0.235699 | 0.486037 | 0.592470 | — | — | — |
| basic_streambuf_select.test | LINK | 0.237223 | 0.482958 | 0.596593 | — | — | — |
| basic_waitable_timer.test | LINK | 0.444653 | 0.999943 | 1.428316 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.452439 | 1.028930 | 1.451463 | — | — | — |
| basic_writable_pipe.test | LINK | 0.456828 | 1.026398 | 1.330267 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.473498 | 1.080426 | 1.607593 | — | — | — |
| bind_allocator.test | RUN | 0.790385 | 4.070839 | 3.607957 | 0.002426 | 0.002250 | 0.001673 |
| bind_allocator_select.test | RUN | 0.807742 | 4.164464 | 3.590820 | 0.001669 | 0.002336 | 0.002114 |
| bind_cancellation_slot.test | RUN | 0.803671 | 4.165769 | 3.686346 | 0.001353 | 0.001474 | 0.001391 |
| bind_cancellation_slot_select.test | RUN | 0.823658 | 4.103561 | 3.511298 | 0.001401 | 0.001442 | 0.001323 |
| bind_executor.test | RUN | 0.525932 | 2.748724 | 2.299974 | 0.002068 | 0.002452 | 0.001998 |
| bind_executor_select.test | RUN | 0.531799 | 2.876061 | 2.236563 | 0.001923 | 0.001933 | 0.002191 |
| bind_immediate_executor.test | RUN | 0.392308 | 2.417406 | 1.419860 | 0.001308 | 0.001352 | 0.001285 |
| bind_immediate_executor_select.test | RUN | 0.402248 | 2.381611 | 1.576513 | 0.001327 | 0.001347 | 0.001338 |
| buffer.test | RUN | 0.260280 | 0.914470 | 0.834436 | 0.001306 | 0.001281 | 0.001302 |
| buffer_select.test | RUN | 0.271600 | 0.919110 | 0.846142 | 0.001250 | 0.001347 | 0.001247 |
| buffer_registration.test | LINK | 0.183627 | 0.461767 | 0.487466 | — | — | — |
| buffer_registration_select.test | LINK | 0.182409 | 0.462643 | 0.492691 | — | — | — |
| buffered_read_stream.test | RUN | 0.919085 | 6.481580 | 5.395167 | 0.001731 | 0.002230 | 0.002264 |
| buffered_read_stream_select.test | RUN | 0.922283 | 6.629816 | 5.578781 | 0.001615 | 0.002220 | 0.002096 |
| buffered_stream.test | RUN | 1.679260 | 10.011767 | 9.155599 | 0.002214 | 0.002269 | 0.002179 |
| buffered_stream_select.test | RUN | 1.752661 | 10.058089 | 8.882330 | 0.002258 | 0.002176 | 0.002009 |
| buffered_write_stream.test | RUN | 1.619387 | 8.637307 | 7.859769 | 0.002222 | 0.002238 | 0.002236 |
| buffered_write_stream_select.test | RUN | 1.645715 | 8.721374 | 7.466442 | 0.002208 | 0.002168 | 0.002166 |
| buffers_iterator.test | RUN | 0.408582 | 0.781998 | 1.227153 | 0.001709 | 0.001789 | 0.001594 |
| buffers_iterator_select.test | RUN | 0.413343 | 0.784743 | 1.226859 | 0.001770 | 0.001776 | 0.001521 |
| cancel_after.test | RUN | 1.266027 | 6.678944 | 5.756376 | 0.004256 | 0.004359 | 0.004178 |
| cancel_after_select.test | RUN | 1.274095 | 6.686272 | 5.688906 | 0.004653 | 0.004117 | 0.003686 |
| cancel_at.test | RUN | 1.223819 | 5.780156 | 5.333284 | 0.003267 | 0.003691 | 0.003332 |
| cancel_at_select.test | RUN | 1.163805 | 5.542718 | 5.301159 | 0.003694 | 0.003687 | 0.003382 |
| cancellation_signal.test | LINK | 0.129164 | 0.266876 | 0.318089 | — | — | — |
| cancellation_signal_select.test | LINK | 0.134229 | 0.270167 | 0.313033 | — | — | — |
| cancellation_state.test | LINK | 0.196351 | 0.274300 | 0.318336 | — | — | — |
| cancellation_state_select.test | LINK | 0.206342 | 0.266325 | 0.317237 | — | — | — |
| cancellation_type.test | LINK | 0.155487 | 0.211352 | 0.417652 | — | — | — |
| cancellation_type_select.test | LINK | 0.157415 | 0.207591 | 0.417179 | — | — | — |
| co_composed.test | RUN | 0.155814 | 0.211581 | 0.410813 | 0.001602 | 0.001188 | 0.001478 |
| co_composed_select.test | RUN | 0.158441 | 0.212769 | 0.405875 | 0.001467 | 0.001312 | 0.001344 |
| co_spawn.test | LINK | 0.157513 | 0.209328 | 0.411305 | — | — | — |
| co_spawn_select.test | LINK | 0.161090 | 0.214937 | 0.410041 | — | — | — |
| completion_condition.test | LINK | 0.202108 | 0.371997 | 0.555395 | — | — | — |
| completion_condition_select.test | LINK | 0.201249 | 0.448578 | 0.554414 | — | — | — |
| compose.test | RUN | 1.008660 | 5.182754 | 4.579231 | 0.002414 | 0.001711 | 0.001805 |
| compose_select.test | RUN | 1.013513 | 5.061509 | 4.555667 | 0.002358 | 0.002155 | 0.002158 |
| composed.test | RUN | 0.964402 | 5.093336 | 4.541563 | 0.002073 | 0.001978 | 0.001742 |
| composed_select.test | RUN | 0.949558 | 5.004636 | 4.511195 | 0.001697 | 0.001887 | 0.001674 |
| config.test | RUN | 0.466262 | 3.234517 | 2.171525 | 0.001933 | 0.001944 | 0.001750 |
| config_select.test | RUN | 0.515339 | 3.522443 | 2.376119 | 0.001914 | 0.001690 | 0.001719 |
| connect.test | LINK | 1.795174 | 10.707979 | 9.626355 | — | — | — |
| connect_select.test | LINK | 1.814820 | 10.758309 | 9.703538 | — | — | — |
| connect_pipe.test | RUN | 0.856062 | 4.139348 | 3.540398 | 0.001906 | 0.001906 | 0.001818 |
| connect_pipe_select.test | RUN | 0.884041 | 4.308086 | 3.767528 | 0.001733 | 0.001836 | 0.001834 |
| consign.test | RUN | 0.731613 | 4.012628 | 3.224486 | 0.001801 | 0.001833 | 0.001760 |
| consign_select.test | RUN | 0.733967 | 4.110945 | 3.212347 | 0.001790 | 0.001849 | 0.001805 |
| coroutine.test | LINK | 0.164304 | 0.391018 | 0.446909 | — | — | — |
| coroutine_select.test | LINK | 0.166360 | 0.395213 | 0.454620 | — | — | — |
| deadline_timer.test | RUN | 1.062494 | 5.252853 | 4.654624 | 0.003635 | 0.003614 | 0.003538 |
| deadline_timer_select.test | RUN | 1.086751 | 5.168060 | 4.586778 | 0.003623 | 0.003543 | 0.003324 |
| deferred.test | RUN | 0.169178 | 0.368132 | 0.446091 | 0.002118 | 0.001668 | 0.001734 |
| deferred_select.test | RUN | 0.179248 | 0.371940 | 0.443649 | 0.001620 | 0.001688 | 0.001639 |
| detached.test | LINK | 0.190228 | 0.410117 | 0.494838 | — | — | — |
| detached_select.test | LINK | 0.192953 | 0.397558 | 0.493503 | — | — | — |
| disposition.test | RUN | 0.267536 | 0.974189 | 0.916225 | 0.001344 | 0.001772 | 0.001767 |
| disposition_select.test | RUN | 0.214034 | 0.964609 | 0.913496 | 0.001334 | 0.001806 | 0.001854 |
| error.test | RUN | 0.163796 | 0.938940 | 0.832326 | 0.001350 | 0.001866 | 0.001742 |
| error_select.test | RUN | 0.161780 | 0.928864 | 0.817553 | 0.001273 | 0.001816 | 0.001723 |
| file_base.test | LINK | 0.200489 | 0.761740 | 0.871310 | — | — | — |
| file_base_select.test | LINK | 0.198681 | 0.762949 | 0.818440 | — | — | — |
| fwd_first.test | LINK | 0.461001 | 1.140547 | 1.540020 | — | — | — |
| fwd_last.test | LINK | 0.457303 | 1.029823 | 1.549981 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.170453 | 0.424904 | 0.558636 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.170967 | 0.423211 | 0.549173 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.782984 | 3.932900 | 3.307822 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.767270 | 4.110379 | 3.219227 | — | — | — |
| generic_raw_protocol.test | LINK | 0.783115 | 3.952986 | 3.310514 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.768566 | 4.123616 | 3.235277 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.679794 | 3.346693 | 2.811245 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.666723 | 3.406652 | 2.809336 | — | — | — |
| generic_stream_protocol.test | LINK | 0.721833 | 3.602212 | 3.002859 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.721889 | 3.746554 | 3.018882 | — | — | — |
| high_resolution_timer.test | LINK | 0.291482 | 0.636025 | 0.864934 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.293011 | 0.660765 | 0.893635 | — | — | — |
| immediate.test | LINK | 0.199258 | 0.486875 | 0.530993 | — | — | — |
| immediate_select.test | LINK | 0.196836 | 0.487809 | 0.535472 | — | — | — |
| inline_executor.test | RUN | 0.246376 | 0.769106 | 0.807814 | 0.001333 | 0.001310 | 0.001180 |
| inline_executor_select.test | RUN | 0.248138 | 0.762874 | 0.811779 | 0.001325 | 0.001322 | 0.001254 |
| inline_or_executor.test | RUN | 0.423395 | 2.351369 | 1.621429 | 0.001240 | 0.001321 | 0.001761 |
| inline_or_executor_select.test | RUN | 0.441460 | 2.374244 | 1.776343 | 0.001220 | 0.001335 | 0.001297 |
| io_context.test | RUN | 0.634739 | 3.579406 | 2.810677 | 0.002276 | 0.002491 | 0.002309 |
| io_context_select.test | RUN | 0.644945 | 3.491800 | 2.838273 | 0.002175 | 0.002401 | 0.002240 |
| io_context_strand.test | RUN | 0.569814 | 4.130227 | 2.491704 | 0.002238 | 0.002806 | 0.002284 |
| io_context_strand_select.test | RUN | 0.573263 | 4.432991 | 2.451397 | 0.001991 | 0.002162 | 0.002202 |
| ip_address.test | LINK | 0.207702 | 1.085535 | 0.693772 | — | — | — |
| ip_address_select.test | LINK | 0.205284 | 1.080202 | 0.681258 | — | — | — |
| ip_address_v4.test | LINK | 0.213114 | 1.143997 | 0.751935 | — | — | — |
| ip_address_v4_select.test | LINK | 0.209573 | 1.142618 | 0.739164 | — | — | — |
| ip_address_v6.test | LINK | 0.269390 | 1.262994 | 0.928676 | — | — | — |
| ip_address_v6_select.test | LINK | 0.267309 | 1.482704 | 0.910132 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.181097 | 0.495216 | 0.582689 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.181597 | 0.455865 | 0.575590 | — | — | — |
| ip_basic_resolver.test | LINK | 0.294400 | 0.647732 | 0.861781 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.297086 | 0.673770 | 0.889906 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.098533 | 0.209189 | 0.244241 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.097310 | 0.209068 | 0.250222 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.175968 | 0.441730 | 0.568048 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.175664 | 0.439975 | 0.577939 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.169520 | 0.428861 | 0.550747 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.168780 | 0.420396 | 0.554174 | — | — | — |
| ip_host_name.test | RUN | 0.182275 | 0.586605 | 0.629483 | 0.001170 | 0.001297 | 0.001668 |
| ip_host_name_select.test | RUN | 0.182622 | 0.578831 | 0.629769 | 0.001306 | 0.001306 | 0.001636 |
| ip_icmp.test | RUN | 0.967852 | 6.788166 | 6.795474 | 0.001251 | 0.001814 | 0.001599 |
| ip_icmp_select.test | RUN | 0.956764 | 6.674002 | 6.636918 | 0.001334 | 0.001831 | 0.001682 |
| ip_multicast.test | RUN | 0.541704 | 4.320721 | 3.824090 | 0.001477 | 0.002072 | 0.001948 |
| ip_multicast_select.test | RUN | 0.551685 | 4.304553 | 3.785605 | 0.001372 | 0.002040 | 0.001580 |
| ip_resolver_query_base.test | LINK | 0.114293 | 0.374511 | 0.428292 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.113311 | 0.372121 | 0.432588 | — | — | — |
| ip_tcp.test | RUN | 1.471564 | 12.760847 | 10.630249 | 0.001726 | 0.002539 | 0.002439 |
| ip_tcp_select.test | RUN | 1.444366 | 13.291593 | 10.317795 | 0.001701 | 0.002397 | 0.002340 |
| ip_udp.test | RUN | 1.027790 | 9.003165 | 7.307762 | 0.001573 | 0.002036 | 0.001983 |
| ip_udp_select.test | RUN | 1.008512 | 9.288059 | 7.112842 | 0.001580 | 0.002250 | 0.002012 |
| ip_unicast.test | RUN | 0.500725 | 3.869406 | 3.347205 | 0.001437 | 0.001831 | 0.001922 |
| ip_unicast_select.test | RUN | 0.507717 | 3.989690 | 3.311233 | 0.001264 | 0.001794 | 0.001904 |
| ip_v6_only.test | RUN | 0.503766 | 3.939006 | 3.477408 | 0.001398 | 0.001629 | 0.001807 |
| ip_v6_only_select.test | RUN | 0.520213 | 4.008555 | 3.441286 | 0.001283 | 0.001782 | 0.001804 |
| is_read_buffered.test | RUN | 0.490115 | 1.209640 | 1.795227 | 0.001771 | 0.001695 | 0.001589 |
| is_read_buffered_select.test | RUN | 0.518181 | 1.245849 | 1.793237 | 0.001634 | 0.001676 | 0.001767 |
| is_write_buffered.test | RUN | 0.540577 | 1.208256 | 1.731808 | 0.001728 | 0.001532 | 0.001505 |
| is_write_buffered_select.test | RUN | 0.546468 | 1.237863 | 1.783748 | 0.001522 | 0.001904 | 0.001687 |
| local_basic_endpoint.test | LINK | 0.266783 | 0.676193 | 0.919718 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.267979 | 0.675416 | 0.907914 | — | — | — |
| local_connect_pair.test | LINK | 0.709671 | 3.948277 | 3.195644 | — | — | — |
| local_connect_pair_select.test | LINK | 0.730448 | 3.973929 | 3.150867 | — | — | — |
| local_datagram_protocol.test | LINK | 0.987037 | 5.241470 | 4.546107 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.001116 | 5.300515 | 4.443481 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.010882 | 5.137388 | 4.496092 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.010340 | 5.208833 | 4.439584 | — | — | — |
| local_stream_protocol.test | LINK | 0.922600 | 4.945228 | 4.250899 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.933182 | 4.951204 | 4.219831 | — | — | — |
| placeholders.test | LINK | 0.166253 | 0.374301 | 0.443389 | — | — | — |
| placeholders_select.test | LINK | 0.165322 | 0.370648 | 0.439449 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.465248 | 1.035180 | 1.324612 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.485637 | 1.074172 | 1.588997 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.457548 | 1.039888 | 1.310389 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.475600 | 1.083018 | 1.584944 | — | — | — |
| posix_descriptor_base.test | LINK | 0.190174 | 0.381139 | 0.437240 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.184380 | 0.379682 | 0.426841 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.962446 | 5.029371 | 4.206188 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.963280 | 5.098602 | 4.278327 | — | — | — |
| prepend.test | RUN | 0.721357 | 4.035739 | 3.300578 | 0.001618 | 0.001954 | 0.001699 |
| prepend_select.test | RUN | 0.734648 | 4.148051 | 3.277151 | 0.001796 | 0.001819 | 0.001596 |
| random_access_file.test | LINK | 0.424562 | 0.918601 | 1.073523 | — | — | — |
| random_access_file_select.test | LINK | 0.437953 | 0.976741 | 1.346419 | — | — | — |
| read.test | RUN | 3.796959 | 24.991736 | 19.276667 | 0.002734 | 0.002481 | 0.002450 |
| read_select.test | RUN | 3.830543 | 24.897558 | 19.439833 | 0.002574 | 0.002313 | 0.002485 |
| read_at.test | RUN | 3.642292 | 32.943478 | 25.948238 | 0.003062 | 0.002938 | 0.002808 |
| read_at_select.test | RUN | 3.657468 | 32.982617 | 26.112694 | 0.003456 | 0.003049 | 0.002988 |
| read_until.test | RUN | 1.630661 | 9.698025 | 7.051988 | 0.001510 | 0.002298 | 0.001998 |
| read_until_select.test | RUN | 1.650251 | 9.805316 | 7.265122 | 0.002039 | 0.002090 | 0.001815 |
| readable_pipe.test | LINK | 0.774481 | 3.893137 | 3.284611 | — | — | — |
| readable_pipe_select.test | LINK | 0.804814 | 4.284227 | 3.494233 | — | — | — |
| recycling_allocator.test | RUN | 0.222761 | 0.585553 | 0.641607 | 0.001766 | 0.001742 | 0.001685 |
| recycling_allocator_select.test | RUN | 0.224814 | 0.590998 | 0.638494 | 0.001857 | 0.001660 | 0.001700 |
| redirect_disposition.test | LINK | 0.997903 | 5.666322 | 4.959433 | — | — | — |
| redirect_disposition_select.test | LINK | 1.008438 | 5.606246 | 4.933632 | — | — | — |
| redirect_error.test | LINK | 0.900292 | 4.742289 | 4.328496 | — | — | — |
| redirect_error_select.test | LINK | 0.918002 | 4.709796 | 4.323391 | — | — | — |
| registered_buffer.test | LINK | 0.223618 | 0.475507 | 0.570694 | — | — | — |
| registered_buffer_select.test | LINK | 0.221806 | 0.462257 | 0.576759 | — | — | — |
| signal_set.test | RUN | 0.741101 | 3.984452 | 3.077796 | 0.001722 | 0.001698 | 0.001699 |
| signal_set_select.test | RUN | 0.773752 | 4.137071 | 3.402164 | 0.001712 | 0.001848 | 0.001736 |
| signal_set_base.test | LINK | 0.178827 | 0.379879 | 0.411640 | — | — | — |
| signal_set_base_select.test | LINK | 0.175759 | 0.380180 | 0.417121 | — | — | — |
| socket_base.test | RUN | 0.970039 | 5.910123 | 4.649030 | 0.001790 | 0.001950 | 0.001866 |
| socket_base_select.test | RUN | 0.967162 | 5.720506 | 4.637878 | 0.001881 | 0.001918 | 0.001874 |
| spawn.test | RUN | 1.557824 | 9.594708 | 8.077091 | 0.002070 | 0.002030 | 0.002064 |
| spawn_select.test | RUN | 1.593369 | 9.527313 | 8.073062 | 0.002048 | 0.002064 | 0.002028 |
| static_thread_pool.test | RUN | 0.405290 | 0.904019 | 1.032411 | 0.001608 | 0.001732 | 0.001687 |
| static_thread_pool_select.test | RUN | 0.423670 | 0.885329 | 1.334055 | 0.001555 | 0.001547 | 0.001634 |
| steady_timer.test | LINK | 0.447743 | 1.014924 | 1.434308 | — | — | — |
| steady_timer_select.test | LINK | 0.465687 | 1.041510 | 1.467459 | — | — | — |
| strand.test | RUN | 1.000650 | 5.434552 | 4.874869 | 0.002572 | 0.002696 | 0.002722 |
| strand_select.test | RUN | 1.033757 | 5.352039 | 4.733680 | 0.002768 | 0.002659 | 0.002763 |
| stream_file.test | LINK | 0.421155 | 0.934001 | 1.063921 | — | — | — |
| stream_file_select.test | LINK | 0.449550 | 0.992607 | 1.356621 | — | — | — |
| streambuf.test | RUN | 0.232627 | 0.640576 | 0.762745 | 0.001184 | 0.001281 | 0.001678 |
| streambuf_select.test | RUN | 0.174525 | 0.573581 | 0.766598 | 0.001185 | 0.001318 | 0.001758 |
| system_timer.test | LINK | 0.621995 | 3.342021 | 3.063487 | — | — | — |
| system_timer_select.test | LINK | 0.632869 | 3.326422 | 2.823912 | — | — | — |
| system_context.test | LINK | 0.262144 | 0.565264 | 0.634819 | — | — | — |
| system_context_select.test | LINK | 0.271091 | 0.614210 | 0.804368 | — | — | — |
| system_executor.test | LINK | 0.356358 | 1.899402 | 1.281221 | — | — | — |
| system_executor_select.test | LINK | 0.371808 | 1.871622 | 1.441971 | — | — | — |
| this_coro.test | LINK | 0.100181 | 0.211363 | 0.243992 | — | — | — |
| this_coro_select.test | LINK | 0.100254 | 0.211131 | 0.244094 | — | — | — |
| thread_pool.test | RUN | 0.427358 | 3.216499 | 1.683673 | 0.002500 | 0.003176 | 0.002635 |
| thread_pool_select.test | RUN | 0.443575 | 3.319740 | 1.828148 | 0.002353 | 0.003482 | 0.002626 |
| time_traits.test | LINK | 0.219148 | 0.712608 | 0.625813 | — | — | — |
| time_traits_select.test | LINK | 0.217733 | 0.709162 | 0.617626 | — | — | — |
| ts_buffer.test | LINK | 0.215091 | 0.792930 | 0.772453 | — | — | — |
| ts_buffer_select.test | LINK | 0.211955 | 0.788796 | 0.900433 | — | — | — |
| ts_executor.test | LINK | 0.305706 | 1.072968 | 1.385312 | — | — | — |
| ts_executor_select.test | LINK | 0.320191 | 1.158790 | 1.655261 | — | — | — |
| ts_internet.test | LINK | 0.339770 | 1.213614 | 1.701469 | — | — | — |
| ts_internet_select.test | LINK | 0.338431 | 1.234131 | 1.767893 | — | — | — |
| ts_io_context.test | LINK | 0.272579 | 0.915066 | 1.063497 | — | — | — |
| ts_io_context_select.test | LINK | 0.279934 | 0.957788 | 1.324455 | — | — | — |
| ts_net.test | LINK | 0.395855 | 1.422251 | 2.134048 | — | — | — |
| ts_net_select.test | LINK | 0.405601 | 1.450471 | 2.159556 | — | — | — |
| ts_netfwd.test | LINK | 0.411892 | 1.443634 | 2.111129 | — | — | — |
| ts_netfwd_select.test | LINK | 0.416333 | 1.458734 | 2.180516 | — | — | — |
| ts_socket.test | LINK | 0.330618 | 1.131432 | 1.622149 | — | — | — |
| ts_socket_select.test | LINK | 0.333223 | 1.142165 | 1.644787 | — | — | — |
| ts_timer.test | LINK | 0.291981 | 1.000093 | 1.419292 | — | — | — |
| ts_timer_select.test | LINK | 0.293797 | 1.057437 | 1.444518 | — | — | — |
| use_awaitable.test | LINK | 0.099726 | 0.341549 | 0.406141 | — | — | — |
| use_awaitable_select.test | LINK | 0.098678 | 0.341100 | 0.409178 | — | — | — |
| wait_traits.test | LINK | 0.097567 | 0.342732 | 0.403386 | — | — | — |
| wait_traits_select.test | LINK | 0.098522 | 0.340584 | 0.400191 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.100093 | 0.340709 | 0.385579 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.096791 | 0.338698 | 0.407506 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.100020 | 0.336697 | 0.409571 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.113991 | 0.330434 | 0.394941 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.139101 | 0.322891 | 0.400347 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.138050 | 0.335691 | 0.404338 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.154581 | 0.341213 | 0.398844 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.153832 | 0.335839 | 0.405539 | — | — | — |
| windows_object_handle.test | LINK | 0.426615 | 0.921566 | 1.075461 | — | — | — |
| windows_object_handle_select.test | LINK | 0.433900 | 0.971057 | 1.345343 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.434331 | 0.972931 | 1.174175 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.460467 | 1.030535 | 1.445913 | — | — | — |
| windows_random_access_handle.test | LINK | 0.419238 | 0.936586 | 1.072032 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.436619 | 0.979180 | 1.338970 | — | — | — |
| windows_stream_handle.test | LINK | 0.422969 | 0.907968 | 1.075017 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.440927 | 0.974706 | 1.354611 | — | — | — |
| writable_pipe.test | LINK | 0.770572 | 4.067482 | 3.437084 | — | — | — |
| writable_pipe_select.test | LINK | 0.800106 | 4.220411 | 3.562802 | — | — | — |
| write.test | RUN | 3.698515 | 20.549269 | 19.035027 | 0.002764 | 0.002486 | 0.002454 |
| write_select.test | RUN | 3.724509 | 20.520435 | 19.177389 | 0.002555 | 0.002398 | 0.002410 |
| write_at.test | RUN | 3.577675 | 27.554351 | 24.037922 | 0.002668 | 0.002854 | 0.002692 |
| write_at_select.test | RUN | 3.601963 | 27.664363 | 24.223434 | 0.002884 | 0.002880 | 0.002725 |
| any_executor.test | RUN | 1.192460 | 9.222251 | 8.120627 | 0.002256 | 0.002821 | 0.002714 |
| blocking.test | RUN | 2.187558 | 12.013583 | 15.893744 | 0.005308 | 0.005347 | 0.005138 |
| blocking_adaptation.test | RUN | 1.084043 | 5.141189 | 7.186210 | 0.003104 | 0.003236 | 0.003254 |
| context_as.test | RUN | 0.649041 | 3.566659 | 2.410688 | 0.002006 | 0.001930 | 0.001853 |
| executor.test | RUN | 0.160001 | 0.354166 | 0.419897 | 0.001766 | 0.001784 | 0.001770 |
| inline_exception_handling.test | RUN | 2.195314 | 11.114854 | 15.970192 | 0.005030 | 0.003357 | 0.003417 |
| invocable_archetype.test | RUN | 0.154202 | 0.352012 | 0.413132 | 0.001792 | 0.001662 | 0.001678 |
| mapping.test | RUN | 1.989308 | 11.258295 | 15.571097 | 0.003256 | 0.003571 | 0.003669 |
| outstanding_work.test | RUN | 1.008863 | 5.006635 | 6.865826 | 0.003198 | 0.003222 | 0.003238 |
| prefer_only.test | RUN | 0.365153 | 1.954372 | 1.539748 | 0.001800 | 0.001786 | 0.001702 |
| relationship.test | RUN | 0.940601 | 4.239372 | 6.251857 | 0.002132 | 0.002142 | 0.002200 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 0.997×, 1.001× | 1.000× |
| clang | 0.995× | 0.993×, 0.996× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 2 | 0.001702s | 0.001697s | 0.001724s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001681s | 0.001701s | 0.001722s | byte equality observed |
| any_completion_handler.test | 10 | 0.001374s | 0.001384s | 0.001325s | byte equality observed |
| any_completion_handler_select.test | 9 | 0.001391s | 0.001383s | 0.001355s | byte equality observed |
| any_io_executor.test | 2 | 0.001718s | 0.001736s | 0.001714s | byte equality observed |
| any_io_executor_select.test | 5 | 0.001726s | 0.001669s | 0.001747s | byte equality observed |
| append.test | 10 | 0.001320s | 0.001311s | 0.001293s | byte equality observed |
| append_select.test | 6 | 0.001281s | 0.001295s | 0.001302s | byte equality observed |
| as_tuple.test | 7 | 0.001398s | 0.001381s | 0.001339s | byte equality observed |
| as_tuple_select.test | 9 | 0.001320s | 0.001327s | 0.001247s | byte equality observed |
| bind_allocator.test | 1 | 0.001856s | 0.001767s | 0.001768s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001468s | 0.001491s | 0.001512s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001208s | 0.001185s | 0.001162s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001081s | 0.001069s | 0.001096s | byte equality observed |
| bind_executor.test | 1 | 0.001820s | 0.001747s | 0.001745s | byte equality observed |
| bind_executor_select.test | 1 | 0.001896s | 0.001940s | 0.001903s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001161s | 0.001134s | 0.001132s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001132s | 0.001143s | 0.001124s | byte equality observed |
| buffer.test | 10 | 0.001109s | 0.001129s | 0.001087s | byte equality observed |
| buffer_select.test | 10 | 0.001082s | 0.001105s | 0.001056s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001403s | 0.001428s | 0.001380s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001346s | 0.001339s | 0.001326s | byte equality observed |
| buffered_stream.test | 9 | 0.001394s | 0.001344s | 0.001390s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001361s | 0.001331s | 0.001341s | byte equality observed |
| buffered_write_stream.test | 7 | 0.001341s | 0.001346s | 0.001370s | byte equality observed |
| buffered_write_stream_select.test | 8 | 0.001380s | 0.001369s | 0.001360s | byte equality observed |
| buffers_iterator.test | 10 | 0.001088s | 0.001064s | 0.001071s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001011s | 0.000987s | 0.000981s | byte equality observed |
| cancel_after.test | 1 | 0.003777s | 0.003599s | 0.003646s | byte equality observed |
| cancel_after_select.test | 1 | 0.003170s | 0.003168s | 0.003197s | byte equality observed |
| cancel_at.test | 1 | 0.003692s | 0.003679s | 0.003639s | byte equality observed |
| cancel_at_select.test | 1 | 0.003688s | 0.003789s | 0.003437s | byte equality observed |
| co_composed.test | 10 | 0.001062s | 0.001087s | 0.001068s | byte equality observed |
| co_composed_select.test | 10 | 0.001030s | 0.001045s | 0.001013s | byte equality observed |
| compose.test | 1 | 0.001837s | 0.001786s | 0.001788s | byte equality observed |
| compose_select.test | 1 | 0.001540s | 0.001518s | 0.001499s | byte equality observed |
| composed.test | 1 | 0.002018s | 0.001956s | 0.001981s | byte equality observed |
| composed_select.test | 1 | 0.001691s | 0.001716s | 0.001638s | byte equality observed |
| config.test | 10 | 0.001161s | 0.001151s | 0.001123s | byte equality observed |
| config_select.test | 8 | 0.001188s | 0.001253s | 0.001160s | byte equality observed |
| connect_pipe.test | 10 | 0.001160s | 0.001167s | 0.001156s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001171s | 0.001179s | 0.001209s | byte equality observed |
| consign.test | 10 | 0.001175s | 0.001190s | 0.001192s | byte equality observed |
| consign_select.test | 10 | 0.001121s | 0.001092s | 0.001094s | byte equality observed |
| deadline_timer.test | 1 | 0.002495s | 0.002564s | 0.002477s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002292s | 0.002284s | 0.002216s | byte equality observed |
| deferred.test | 9 | 0.001042s | 0.001061s | 0.001035s | byte equality observed |
| deferred_select.test | 10 | 0.000977s | 0.000972s | 0.000976s | byte equality observed |
| disposition.test | 10 | 0.001024s | 0.001021s | 0.001013s | byte equality observed |
| disposition_select.test | 10 | 0.001027s | 0.001034s | 0.001001s | byte equality observed |
| error.test | 10 | 0.001006s | 0.001027s | 0.001037s | byte equality observed |
| error_select.test | 10 | 0.001019s | 0.001027s | 0.001015s | byte equality observed |
| inline_executor.test | 10 | 0.001021s | 0.001038s | 0.001027s | byte equality observed |
| inline_executor_select.test | 10 | 0.001027s | 0.001046s | 0.001024s | byte equality observed |
| inline_or_executor.test | 10 | 0.001028s | 0.001048s | 0.001028s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001020s | 0.001046s | 0.001022s | byte equality observed |
| io_context.test | 1 | 0.002058s | 0.002037s | 0.002097s | byte equality observed |
| io_context_select.test | 1 | 0.002256s | 0.002260s | 0.002012s | byte equality observed |
| io_context_strand.test | 1 | 0.002282s | 0.002342s | 0.002300s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001992s | 0.001975s | 0.002040s | byte equality observed |
| ip_host_name.test | 10 | 0.001058s | 0.001053s | 0.001133s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000990s | 0.000984s | 0.001092s | byte equality observed |
| ip_icmp.test | 10 | 0.001031s | 0.001030s | 0.001103s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001010s | 0.001019s | 0.001092s | byte equality observed |
| ip_multicast.test | 10 | 0.001127s | 0.001116s | 0.001189s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001105s | 0.001089s | 0.001199s | byte equality observed |
| ip_tcp.test | 10 | 0.001401s | 0.001386s | 0.001453s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001352s | 0.001355s | 0.001467s | byte equality observed |
| ip_udp.test | 10 | 0.001128s | 0.001118s | 0.001168s | byte equality observed |
| ip_udp_select.test | 10 | 0.001121s | 0.001099s | 0.001205s | byte equality observed |
| ip_unicast.test | 10 | 0.001081s | 0.001068s | 0.001151s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001073s | 0.001061s | 0.001146s | byte equality observed |
| ip_v6_only.test | 10 | 0.001080s | 0.001095s | 0.001139s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001059s | 0.001072s | 0.001114s | byte equality observed |
| is_read_buffered.test | 10 | 0.000994s | 0.000981s | 0.001053s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001001s | 0.000998s | 0.001071s | byte equality observed |
| is_write_buffered.test | 10 | 0.000995s | 0.001024s | 0.001071s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001004s | 0.001070s | 0.001092s | byte equality observed |
| prepend.test | 10 | 0.001105s | 0.001180s | 0.001125s | byte equality observed |
| prepend_select.test | 10 | 0.001127s | 0.001133s | 0.001109s | byte equality observed |
| read.test | 10 | 0.001618s | 0.001575s | 0.001491s | byte equality observed |
| read_at.test | 10 | 0.001974s | 0.002065s | 0.001914s | byte equality observed |
| read_at_select.test | 10 | 0.001998s | 0.002036s | 0.001873s | byte equality observed |
| read_select.test | 10 | 0.001591s | 0.001558s | 0.001514s | byte equality observed |
| read_until.test | 10 | 0.001290s | 0.001288s | 0.001262s | byte equality observed |
| read_until_select.test | 10 | 0.001324s | 0.001304s | 0.001236s | byte equality observed |
| recycling_allocator.test | 10 | 0.001063s | 0.001084s | 0.001058s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001072s | 0.001063s | 0.001051s | byte equality observed |
| signal_set.test | 10 | 0.001102s | 0.001135s | 0.001047s | byte equality observed |
| signal_set_select.test | 10 | 0.001104s | 0.001092s | 0.001078s | byte equality observed |
| socket_base.test | 10 | 0.001206s | 0.001212s | 0.001180s | byte equality observed |
| socket_base_select.test | 10 | 0.001170s | 0.001169s | 0.001153s | byte equality observed |
| spawn.test | 10 | 0.001367s | 0.001293s | 0.001303s | byte equality observed |
| spawn_select.test | 10 | 0.001308s | 0.001298s | 0.001333s | byte equality observed |
| static_thread_pool.test | 10 | 0.001065s | 0.001041s | 0.001048s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001027s | 0.001032s | 0.001046s | byte equality observed |
| strand.test | 1 | 0.002128s | 0.002112s | 0.002192s | byte equality observed |
| strand_select.test | 1 | 0.001761s | 0.001760s | 0.001756s | byte equality observed |
| streambuf.test | 10 | 0.001097s | 0.001122s | 0.001113s | byte equality observed |
| streambuf_select.test | 10 | 0.001098s | 0.001099s | 0.001130s | byte equality observed |
| thread_pool.test | 9 | 0.002424s | 0.002388s | 0.002409s | byte equality observed |
| thread_pool_select.test | 9 | 0.002380s | 0.002403s | 0.002419s | byte equality observed |
| write.test | 10 | 0.001616s | 0.001536s | 0.001613s | byte equality observed |
| write_at.test | 10 | 0.001795s | 0.001753s | 0.001691s | byte equality observed |
| write_at_select.test | 10 | 0.001740s | 0.001787s | 0.001712s | byte equality observed |
| write_select.test | 10 | 0.001591s | 0.001530s | 0.001540s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
