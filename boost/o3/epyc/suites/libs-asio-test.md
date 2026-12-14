# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.845900 | 5.017183 | 5.307586 | 0.002684 | 0.002652 | 0.002882 |
| any_completion_executor_select.test | RUN | 0.893757 | 5.004411 | 5.787814 | 0.002880 | 0.002852 | 0.002394 |
| any_completion_handler.test | RUN | 0.979219 | 4.575955 | 4.898050 | 0.002224 | 0.002144 | 0.002394 |
| any_completion_handler_select.test | RUN | 1.026671 | 4.605312 | 4.932809 | 0.002140 | 0.002290 | 0.002297 |
| any_io_executor.test | RUN | 0.925123 | 5.426018 | 5.720814 | 0.002624 | 0.002735 | 0.002782 |
| any_io_executor_select.test | RUN | 0.940392 | 5.380892 | 6.058273 | 0.002902 | 0.003019 | 0.002770 |
| append.test | RUN | 0.801804 | 4.258963 | 4.421520 | 0.001980 | 0.002580 | 0.002026 |
| append_select.test | RUN | 0.855664 | 4.287434 | 4.334676 | 0.002066 | 0.002029 | 0.002004 |
| as_tuple.test | RUN | 1.063527 | 5.130320 | 5.921903 | 0.002390 | 0.002254 | 0.002263 |
| as_tuple_select.test | RUN | 1.107969 | 5.167772 | 5.887364 | 0.002096 | 0.002409 | 0.002117 |
| associated_allocator.test | LINK | 0.260333 | 0.470598 | 0.748813 | — | — | — |
| associated_allocator_select.test | LINK | 0.237505 | 0.488250 | 0.731599 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.256856 | 0.539129 | 0.760723 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.255412 | 0.543276 | 0.741974 | — | — | — |
| associated_executor.test | LINK | 0.376616 | 0.900971 | 1.220508 | — | — | — |
| associated_executor_select.test | LINK | 0.366870 | 0.910668 | 1.244735 | — | — | — |
| associated_immediate_executor.test | LINK | 0.346065 | 0.814110 | 1.139568 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.349116 | 0.832101 | 1.136190 | — | — | — |
| associator.test | LINK | 0.192428 | 0.397022 | 0.589503 | — | — | — |
| associator_select.test | LINK | 0.191382 | 0.403568 | 0.576278 | — | — | — |
| awaitable.test | LINK | 0.191229 | 0.393144 | 0.541873 | — | — | — |
| awaitable_select.test | LINK | 0.186532 | 0.374208 | 0.589463 | — | — | — |
| basic_datagram_socket.test | LINK | 0.572270 | 1.219342 | 2.346826 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.586126 | 1.276138 | 2.352556 | — | — | — |
| basic_deadline_timer.test | LINK | 0.680265 | 1.463494 | 2.677265 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.697074 | 1.473275 | 2.744916 | — | — | — |
| basic_file.test | LINK | 0.194046 | 0.409795 | 0.593615 | — | — | — |
| basic_file_select.test | LINK | 0.187440 | 0.392398 | 0.584066 | — | — | — |
| basic_random_access_file.test | LINK | 0.196794 | 0.396006 | 0.596365 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.195759 | 0.405020 | 0.573184 | — | — | — |
| basic_raw_socket.test | LINK | 0.573274 | 1.215697 | 2.345290 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.581900 | 1.266896 | 2.412173 | — | — | — |
| basic_readable_pipe.test | LINK | 0.557281 | 1.179251 | 1.960223 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.592467 | 1.255180 | 2.406847 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.578823 | 1.226455 | 2.367988 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.591621 | 1.296659 | 2.315328 | — | — | — |
| basic_signal_set.test | LINK | 0.531549 | 1.117354 | 1.759637 | — | — | — |
| basic_signal_set_select.test | LINK | 0.563614 | 1.225373 | 2.182438 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.589805 | 1.228546 | 2.333960 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.613265 | 1.243483 | 2.382397 | — | — | — |
| basic_stream_file.test | LINK | 0.191966 | 0.393682 | 0.569803 | — | — | — |
| basic_stream_file_select.test | LINK | 0.188110 | 0.413001 | 0.552239 | — | — | — |
| basic_stream_socket.test | LINK | 0.569183 | 1.241173 | 2.337550 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.579676 | 1.254065 | 2.398604 | — | — | — |
| basic_streambuf.test | LINK | 0.296722 | 0.592399 | 0.884490 | — | — | — |
| basic_streambuf_select.test | LINK | 0.304412 | 0.597975 | 0.887991 | — | — | — |
| basic_waitable_timer.test | LINK | 0.550609 | 1.150418 | 2.191621 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.552403 | 1.185899 | 2.242437 | — | — | — |
| basic_writable_pipe.test | LINK | 0.574255 | 1.184743 | 1.955660 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.602493 | 1.260494 | 2.484197 | — | — | — |
| bind_allocator.test | RUN | 0.904717 | 4.354040 | 4.842688 | 0.002014 | 0.002506 | 0.002436 |
| bind_allocator_select.test | RUN | 0.916911 | 4.360544 | 4.689404 | 0.002076 | 0.002398 | 0.002522 |
| bind_cancellation_slot.test | RUN | 0.908328 | 4.372046 | 4.834557 | 0.001732 | 0.001620 | 0.001573 |
| bind_cancellation_slot_select.test | RUN | 0.931147 | 4.439469 | 4.637255 | 0.001584 | 0.001658 | 0.001518 |
| bind_executor.test | RUN | 0.560951 | 2.884445 | 2.798202 | 0.002301 | 0.002889 | 0.002836 |
| bind_executor_select.test | RUN | 0.569081 | 3.007792 | 2.951110 | 0.002116 | 0.002790 | 0.002779 |
| bind_immediate_executor.test | RUN | 0.424123 | 2.517518 | 1.864560 | 0.001554 | 0.001572 | 0.001522 |
| bind_immediate_executor_select.test | RUN | 0.431558 | 2.469992 | 2.216680 | 0.001380 | 0.001564 | 0.001552 |
| buffer.test | RUN | 0.261186 | 1.028365 | 1.132094 | 0.001602 | 0.001492 | 0.001488 |
| buffer_select.test | RUN | 0.261048 | 1.023489 | 1.131763 | 0.001598 | 0.001503 | 0.001438 |
| buffer_registration.test | LINK | 0.214321 | 0.525541 | 0.662055 | — | — | — |
| buffer_registration_select.test | LINK | 0.213238 | 0.526183 | 0.660618 | — | — | — |
| buffered_read_stream.test | RUN | 0.922182 | 6.965841 | 7.369368 | 0.001916 | 0.002697 | 0.002713 |
| buffered_read_stream_select.test | RUN | 0.928220 | 7.232846 | 7.242001 | 0.001633 | 0.002555 | 0.002729 |
| buffered_stream.test | RUN | 1.766002 | 10.338096 | 11.230956 | 0.002434 | 0.002526 | 0.002818 |
| buffered_stream_select.test | RUN | 1.817602 | 10.408748 | 11.158920 | 0.002370 | 0.002711 | 0.002718 |
| buffered_write_stream.test | RUN | 1.702169 | 8.941042 | 9.888800 | 0.002426 | 0.002742 | 0.002800 |
| buffered_write_stream_select.test | RUN | 1.679858 | 9.051482 | 9.338310 | 0.002395 | 0.002616 | 0.002706 |
| buffers_iterator.test | RUN | 0.497396 | 0.930571 | 1.724075 | 0.001875 | 0.002142 | 0.002065 |
| buffers_iterator_select.test | RUN | 0.496452 | 0.913335 | 1.716722 | 0.001793 | 0.002174 | 0.002130 |
| cancel_after.test | RUN | 1.373627 | 6.963141 | 7.168305 | 0.003963 | 0.004305 | 0.004387 |
| cancel_after_select.test | RUN | 1.383372 | 6.828190 | 6.907348 | 0.003358 | 0.003878 | 0.003894 |
| cancel_at.test | RUN | 1.262625 | 5.745469 | 6.164688 | 0.003562 | 0.003706 | 0.003633 |
| cancel_at_select.test | RUN | 1.259087 | 5.546054 | 6.107450 | 0.003514 | 0.003590 | 0.003692 |
| cancellation_signal.test | LINK | 0.153033 | 0.312496 | 0.438944 | — | — | — |
| cancellation_signal_select.test | LINK | 0.154204 | 0.321538 | 0.453325 | — | — | — |
| cancellation_state.test | LINK | 0.222538 | 0.319341 | 0.439496 | — | — | — |
| cancellation_state_select.test | LINK | 0.248778 | 0.316841 | 0.448613 | — | — | — |
| cancellation_type.test | LINK | 0.193191 | 0.250555 | 0.344922 | — | — | — |
| cancellation_type_select.test | LINK | 0.192893 | 0.258563 | 0.338681 | — | — | — |
| co_composed.test | RUN | 0.195141 | 0.249711 | 0.345530 | 0.001899 | 0.001516 | 0.001982 |
| co_composed_select.test | RUN | 0.195421 | 0.247640 | 0.553500 | 0.001744 | 0.001454 | 0.002224 |
| co_spawn.test | LINK | 0.192600 | 0.250637 | 0.576952 | — | — | — |
| co_spawn_select.test | LINK | 0.194122 | 0.255664 | 0.572271 | — | — | — |
| completion_condition.test | LINK | 0.246388 | 0.380271 | 0.775195 | — | — | — |
| completion_condition_select.test | LINK | 0.245066 | 0.414060 | 0.798626 | — | — | — |
| compose.test | RUN | 1.088866 | 5.367084 | 5.986167 | 0.002560 | 0.002160 | 0.002470 |
| compose_select.test | RUN | 1.092570 | 5.295485 | 6.033810 | 0.002032 | 0.002372 | 0.002528 |
| composed.test | RUN | 1.025581 | 5.352359 | 5.947385 | 0.002238 | 0.001749 | 0.002145 |
| composed_select.test | RUN | 0.996430 | 5.288790 | 5.660561 | 0.001955 | 0.002046 | 0.002076 |
| config.test | RUN | 0.484528 | 3.571504 | 2.664335 | 0.002049 | 0.001980 | 0.002212 |
| config_select.test | RUN | 0.518257 | 3.690008 | 3.150646 | 0.001968 | 0.002103 | 0.002268 |
| connect.test | LINK | 1.675096 | 11.179326 | 12.038910 | — | — | — |
| connect_select.test | LINK | 1.688313 | 11.204327 | 12.196042 | — | — | — |
| connect_pipe.test | RUN | 0.965866 | 4.346164 | 4.628041 | 0.002220 | 0.002259 | 0.002206 |
| connect_pipe_select.test | RUN | 0.994371 | 4.541185 | 5.104313 | 0.001922 | 0.002427 | 0.002308 |
| consign.test | RUN | 0.821651 | 4.280638 | 4.444000 | 0.002029 | 0.002340 | 0.001988 |
| consign_select.test | RUN | 0.822085 | 4.426306 | 4.304371 | 0.001958 | 0.002218 | 0.001890 |
| coroutine.test | LINK | 0.206565 | 0.464559 | 0.677796 | — | — | — |
| coroutine_select.test | LINK | 0.219027 | 0.460228 | 0.661832 | — | — | — |
| deadline_timer.test | RUN | 1.162921 | 5.523680 | 6.072231 | 0.003961 | 0.003608 | 0.004206 |
| deadline_timer_select.test | RUN | 1.206932 | 5.425484 | 6.158803 | 0.003452 | 0.003538 | 0.003781 |
| deferred.test | RUN | 0.226536 | 0.442860 | 0.656872 | 0.002088 | 0.002080 | 0.001782 |
| deferred_select.test | RUN | 0.230045 | 0.443591 | 0.650564 | 0.001874 | 0.002182 | 0.002010 |
| detached.test | LINK | 0.235779 | 0.473140 | 0.753581 | — | — | — |
| detached_select.test | LINK | 0.238434 | 0.455119 | 0.728524 | — | — | — |
| disposition.test | RUN | 0.197051 | 1.096667 | 1.281460 | 0.001592 | 0.002083 | 0.001887 |
| disposition_select.test | RUN | 0.197327 | 1.068387 | 1.254770 | 0.001457 | 0.002286 | 0.002253 |
| error.test | RUN | 0.180604 | 1.045675 | 1.113582 | 0.001555 | 0.002090 | 0.001966 |
| error_select.test | RUN | 0.183381 | 1.039498 | 1.147616 | 0.001450 | 0.001579 | 0.001931 |
| file_base.test | LINK | 0.228613 | 0.810888 | 1.229424 | — | — | — |
| file_base_select.test | LINK | 0.233884 | 0.704084 | 1.037038 | — | — | — |
| fwd_first.test | LINK | 0.524421 | 1.211215 | 2.135497 | — | — | — |
| fwd_last.test | LINK | 0.526074 | 1.204351 | 2.114279 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.201019 | 0.493071 | 0.764042 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.207726 | 0.490989 | 0.764903 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.781697 | 4.115396 | 3.940291 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.779190 | 4.278142 | 3.875679 | — | — | — |
| generic_raw_protocol.test | LINK | 0.774590 | 4.122255 | 3.862063 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.769832 | 4.248966 | 3.848811 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.682297 | 3.460592 | 3.345262 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.686565 | 3.548979 | 3.337378 | — | — | — |
| generic_stream_protocol.test | LINK | 0.721479 | 3.746441 | 3.625464 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.719664 | 3.865217 | 3.619140 | — | — | — |
| high_resolution_timer.test | LINK | 0.336737 | 0.747484 | 1.191257 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.338735 | 0.760443 | 1.198648 | — | — | — |
| immediate.test | LINK | 0.229249 | 0.558521 | 0.709802 | — | — | — |
| immediate_select.test | LINK | 0.232345 | 0.564563 | 0.712630 | — | — | — |
| inline_executor.test | RUN | 0.285446 | 0.860229 | 1.088498 | 0.001531 | 0.001634 | 0.001609 |
| inline_executor_select.test | RUN | 0.283633 | 0.862517 | 1.087047 | 0.001451 | 0.001579 | 0.001402 |
| inline_or_executor.test | RUN | 0.442424 | 2.470052 | 1.999382 | 0.001734 | 0.001515 | 0.001549 |
| inline_or_executor_select.test | RUN | 0.450110 | 2.544853 | 2.188603 | 0.001473 | 0.001610 | 0.001586 |
| io_context.test | RUN | 0.641292 | 3.752706 | 3.498548 | 0.002608 | 0.002469 | 0.002500 |
| io_context_select.test | RUN | 0.638744 | 3.666909 | 3.469103 | 0.002181 | 0.002384 | 0.002462 |
| io_context_strand.test | RUN | 0.598503 | 4.328650 | 3.683570 | 0.002618 | 0.002320 | 0.002600 |
| io_context_strand_select.test | RUN | 0.619044 | 3.968620 | 4.116522 | 0.002150 | 0.002834 | 0.002974 |
| ip_address.test | LINK | 0.233372 | 1.221213 | 1.747549 | — | — | — |
| ip_address_select.test | LINK | 0.237152 | 1.198377 | 1.645969 | — | — | — |
| ip_address_v4.test | LINK | 0.240379 | 1.283035 | 1.134393 | — | — | — |
| ip_address_v4_select.test | LINK | 0.241086 | 1.195802 | 1.291673 | — | — | — |
| ip_address_v6.test | LINK | 0.268460 | 1.198809 | 1.242364 | — | — | — |
| ip_address_v6_select.test | LINK | 0.269984 | 1.049980 | 1.232909 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.211450 | 0.527950 | 0.815473 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.214001 | 0.524856 | 0.821523 | — | — | — |
| ip_basic_resolver.test | LINK | 0.335367 | 0.749131 | 1.213438 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.348745 | 0.769757 | 1.255614 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.121022 | 0.246762 | 0.342070 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.118697 | 0.245771 | 0.345396 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.217413 | 0.507971 | 0.803136 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.216107 | 0.514134 | 0.806099 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.204863 | 0.497557 | 0.788117 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.202344 | 0.493486 | 0.786440 | — | — | — |
| ip_host_name.test | RUN | 0.211948 | 0.659950 | 1.264565 | 0.001503 | 0.001551 | 0.001608 |
| ip_host_name_select.test | RUN | 0.215247 | 0.653938 | 0.904990 | 0.001456 | 0.001576 | 0.001643 |
| ip_icmp.test | RUN | 0.968380 | 7.391414 | 8.802883 | 0.001599 | 0.002178 | 0.002168 |
| ip_icmp_select.test | RUN | 0.938951 | 7.882691 | 8.532096 | 0.001533 | 0.002035 | 0.002120 |
| ip_multicast.test | RUN | 0.560081 | 4.596963 | 5.030662 | 0.001828 | 0.002288 | 0.002317 |
| ip_multicast_select.test | RUN | 0.564675 | 4.590520 | 5.050224 | 0.001682 | 0.002366 | 0.002186 |
| ip_resolver_query_base.test | LINK | 0.142440 | 0.427250 | 0.614840 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.146334 | 0.436072 | 0.630053 | — | — | — |
| ip_tcp.test | RUN | 1.367807 | 13.062239 | 12.932725 | 0.002187 | 0.003170 | 0.003351 |
| ip_tcp_select.test | RUN | 1.394030 | 13.708355 | 12.529552 | 0.002140 | 0.002871 | 0.002470 |
| ip_udp.test | RUN | 1.019134 | 9.332073 | 8.948551 | 0.001678 | 0.002269 | 0.002293 |
| ip_udp_select.test | RUN | 1.012658 | 9.534667 | 8.862933 | 0.001672 | 0.002336 | 0.002218 |
| ip_unicast.test | RUN | 0.564721 | 4.074005 | 4.448060 | 0.002100 | 0.002226 | 0.002254 |
| ip_unicast_select.test | RUN | 0.654877 | 4.224468 | 4.513796 | 0.002394 | 0.002390 | 0.002464 |
| ip_v6_only.test | RUN | 0.896838 | 4.376633 | 4.662276 | 0.002180 | 0.002246 | 0.001454 |
| ip_v6_only_select.test | RUN | 0.917925 | 4.470589 | 4.662664 | 0.001540 | 0.001902 | 0.002396 |
| is_read_buffered.test | RUN | 0.683059 | 1.390688 | 2.627294 | 0.001646 | 0.002225 | 0.002092 |
| is_read_buffered_select.test | RUN | 0.663654 | 1.430157 | 2.720089 | 0.002026 | 0.002214 | 0.002169 |
| is_write_buffered.test | RUN | 0.642178 | 1.392748 | 2.608957 | 0.001827 | 0.002118 | 0.001814 |
| is_write_buffered_select.test | RUN | 0.635971 | 1.447280 | 2.707829 | 0.001924 | 0.002192 | 0.002053 |
| local_basic_endpoint.test | LINK | 0.332754 | 0.770137 | 1.376119 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.351027 | 0.759188 | 1.463967 | — | — | — |
| local_connect_pair.test | LINK | 0.843547 | 4.235884 | 4.343159 | — | — | — |
| local_connect_pair_select.test | LINK | 0.837900 | 4.228974 | 4.301897 | — | — | — |
| local_datagram_protocol.test | LINK | 1.083154 | 5.432180 | 5.777358 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.110966 | 5.510520 | 5.647610 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.102052 | 5.388992 | 5.785612 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.108227 | 5.524725 | 5.688333 | — | — | — |
| local_stream_protocol.test | LINK | 1.016285 | 5.171978 | 5.466909 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.048854 | 5.180075 | 5.498603 | — | — | — |
| placeholders.test | LINK | 0.203861 | 0.437799 | 0.603323 | — | — | — |
| placeholders_select.test | LINK | 0.210603 | 0.422988 | 0.619746 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.560733 | 1.155612 | 1.967653 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.576858 | 1.240981 | 2.470860 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.566602 | 1.198617 | 1.913647 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.594365 | 1.242098 | 2.435214 | — | — | — |
| posix_descriptor_base.test | LINK | 0.232517 | 0.467811 | 0.666512 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.235898 | 0.452754 | 0.663360 | — | — | — |
| posix_stream_descriptor.test | LINK | 1.069600 | 5.208392 | 5.360911 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.088721 | 5.338391 | 5.661517 | — | — | — |
| prepend.test | RUN | 0.836580 | 4.219685 | 4.440863 | 0.002215 | 0.001992 | 0.001929 |
| prepend_select.test | RUN | 0.848184 | 4.318997 | 4.353723 | 0.001978 | 0.002016 | 0.001970 |
| random_access_file.test | LINK | 0.500800 | 1.042179 | 1.531970 | — | — | — |
| random_access_file_select.test | LINK | 0.523008 | 1.114539 | 2.059688 | — | — | — |
| read.test | RUN | 2.499281 | 25.863747 | 23.879978 | 0.002745 | 0.002801 | 0.002658 |
| read_select.test | RUN | 2.509851 | 25.908073 | 24.304935 | 0.002704 | 0.003003 | 0.002605 |
| read_at.test | RUN | 2.511736 | 35.016240 | 32.928154 | 0.003196 | 0.003576 | 0.003926 |
| read_at_select.test | RUN | 2.534205 | 34.716662 | 32.851343 | 0.003658 | 0.003175 | 0.003641 |
| read_until.test | RUN | 1.284512 | 10.299456 | 8.698768 | 0.002311 | 0.002508 | 0.002382 |
| read_until_select.test | RUN | 1.332401 | 10.368700 | 8.996966 | 0.002313 | 0.002336 | 0.002152 |
| readable_pipe.test | LINK | 0.874455 | 4.308146 | 4.226267 | — | — | — |
| readable_pipe_select.test | LINK | 0.863340 | 4.574280 | 4.686493 | — | — | — |
| recycling_allocator.test | RUN | 0.275873 | 0.634442 | 0.972522 | 0.002022 | 0.002111 | 0.002192 |
| recycling_allocator_select.test | RUN | 0.278838 | 0.654877 | 0.965841 | 0.001734 | 0.002214 | 0.002142 |
| redirect_disposition.test | LINK | 1.125518 | 6.080478 | 6.771946 | — | — | — |
| redirect_disposition_select.test | LINK | 1.146083 | 6.023596 | 6.491617 | — | — | — |
| redirect_error.test | LINK | 1.028602 | 4.994446 | 5.789263 | — | — | — |
| redirect_error_select.test | LINK | 1.021434 | 4.978735 | 5.698345 | — | — | — |
| registered_buffer.test | LINK | 0.279897 | 0.572817 | 0.915099 | — | — | — |
| registered_buffer_select.test | LINK | 0.287479 | 0.558603 | 0.846294 | — | — | — |
| signal_set.test | RUN | 0.838181 | 4.220942 | 4.028927 | 0.002162 | 0.002164 | 0.002018 |
| signal_set_select.test | RUN | 0.882647 | 4.367553 | 4.516104 | 0.002540 | 0.002126 | 0.002168 |
| signal_set_base.test | LINK | 0.223201 | 0.465327 | 0.658189 | — | — | — |
| signal_set_base_select.test | LINK | 0.225284 | 0.462014 | 0.661379 | — | — | — |
| socket_base.test | RUN | 1.016867 | 6.337993 | 6.199440 | 0.001972 | 0.002261 | 0.002484 |
| socket_base_select.test | RUN | 1.024225 | 6.233485 | 6.134282 | 0.002338 | 0.002376 | 0.002332 |
| spawn.test | RUN | 1.748252 | 10.135015 | 10.065218 | 0.002619 | 0.002481 | 0.002598 |
| spawn_select.test | RUN | 1.722542 | 9.979019 | 10.178026 | 0.002383 | 0.002440 | 0.002525 |
| static_thread_pool.test | RUN | 0.494629 | 1.029634 | 1.515522 | 0.002120 | 0.002094 | 0.002094 |
| static_thread_pool_select.test | RUN | 0.516490 | 1.090732 | 2.026352 | 0.001875 | 0.002032 | 0.002172 |
| steady_timer.test | LINK | 0.545836 | 1.174399 | 2.191910 | — | — | — |
| steady_timer_select.test | LINK | 0.550286 | 1.184280 | 2.288363 | — | — | — |
| strand.test | RUN | 1.091394 | 5.658473 | 6.303123 | 0.002647 | 0.002834 | 0.003090 |
| strand_select.test | RUN | 1.123566 | 5.639509 | 6.425568 | 0.002694 | 0.002336 | 0.003004 |
| stream_file.test | LINK | 0.546789 | 1.079411 | 1.577539 | — | — | — |
| stream_file_select.test | LINK | 0.566680 | 1.143428 | 2.119780 | — | — | — |
| streambuf.test | RUN | 0.288539 | 0.887871 | 1.107693 | 0.001651 | 0.001920 | 0.002136 |
| streambuf_select.test | RUN | 0.239892 | 0.691193 | 1.063045 | 0.001506 | 0.001590 | 0.001491 |
| system_timer.test | LINK | 0.646227 | 3.498005 | 4.100772 | — | — | — |
| system_timer_select.test | LINK | 0.644223 | 3.461986 | 3.664537 | — | — | — |
| system_context.test | LINK | 0.305346 | 0.652323 | 0.849365 | — | — | — |
| system_context_select.test | LINK | 0.321500 | 0.699418 | 1.120690 | — | — | — |
| system_executor.test | LINK | 0.389113 | 2.024031 | 1.619047 | — | — | — |
| system_executor_select.test | LINK | 0.404659 | 1.974293 | 1.856429 | — | — | — |
| this_coro.test | LINK | 0.120782 | 0.249542 | 0.344991 | — | — | — |
| this_coro_select.test | LINK | 0.123003 | 0.249488 | 0.348117 | — | — | — |
| thread_pool.test | RUN | 0.463577 | 3.523622 | 2.644621 | 0.003291 | 0.004008 | 0.003673 |
| thread_pool_select.test | RUN | 0.472987 | 3.842413 | 2.736258 | 0.003157 | 0.003338 | 0.003730 |
| time_traits.test | LINK | 0.264260 | 0.871956 | 1.328795 | — | — | — |
| time_traits_select.test | LINK | 0.264042 | 0.848261 | 1.248034 | — | — | — |
| ts_buffer.test | LINK | 0.261695 | 0.906881 | 1.222888 | — | — | — |
| ts_buffer_select.test | LINK | 0.256180 | 0.908649 | 1.346974 | — | — | — |
| ts_executor.test | LINK | 0.347293 | 1.244452 | 2.008598 | — | — | — |
| ts_executor_select.test | LINK | 0.370688 | 1.325043 | 2.568123 | — | — | — |
| ts_internet.test | LINK | 0.390569 | 1.409857 | 2.645579 | — | — | — |
| ts_internet_select.test | LINK | 0.389712 | 1.405584 | 2.658288 | — | — | — |
| ts_io_context.test | LINK | 0.315539 | 1.055639 | 1.573388 | — | — | — |
| ts_io_context_select.test | LINK | 0.327852 | 1.138909 | 2.066891 | — | — | — |
| ts_net.test | LINK | 0.473230 | 1.641122 | 3.211277 | — | — | — |
| ts_net_select.test | LINK | 0.476681 | 1.682652 | 3.204291 | — | — | — |
| ts_netfwd.test | LINK | 0.469293 | 1.680040 | 3.166801 | — | — | — |
| ts_netfwd_select.test | LINK | 0.484685 | 1.685703 | 3.272778 | — | — | — |
| ts_socket.test | LINK | 0.376606 | 1.299193 | 2.507823 | — | — | — |
| ts_socket_select.test | LINK | 0.388157 | 1.334875 | 2.557005 | — | — | — |
| ts_timer.test | LINK | 0.343628 | 1.171180 | 2.220302 | — | — | — |
| ts_timer_select.test | LINK | 0.351697 | 1.214423 | 2.162185 | — | — | — |
| use_awaitable.test | LINK | 0.119839 | 0.399741 | 0.623474 | — | — | — |
| use_awaitable_select.test | LINK | 0.176289 | 0.393223 | 0.598234 | — | — | — |
| wait_traits.test | LINK | 0.186714 | 0.392158 | 0.609033 | — | — | — |
| wait_traits_select.test | LINK | 0.190654 | 0.403982 | 0.609654 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.192091 | 0.405862 | 0.614032 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.195410 | 0.390076 | 0.601222 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.188584 | 0.395994 | 0.585473 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.195770 | 0.391792 | 0.596722 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.189450 | 0.405625 | 0.592487 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.189701 | 0.393722 | 0.589985 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.193780 | 0.399111 | 0.585386 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.194706 | 0.386727 | 0.595827 | — | — | — |
| windows_object_handle.test | LINK | 0.504080 | 1.061728 | 1.568416 | — | — | — |
| windows_object_handle_select.test | LINK | 0.528657 | 1.090956 | 1.995849 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.537930 | 1.152844 | 1.687122 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.554784 | 1.228918 | 2.236717 | — | — | — |
| windows_random_access_handle.test | LINK | 0.511650 | 1.048493 | 1.529284 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.527418 | 1.089845 | 2.004500 | — | — | — |
| windows_stream_handle.test | LINK | 0.517332 | 1.090012 | 1.511539 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.532182 | 1.141845 | 2.114667 | — | — | — |
| writable_pipe.test | LINK | 0.888538 | 4.274223 | 4.551691 | — | — | — |
| writable_pipe_select.test | LINK | 0.911754 | 4.489295 | 4.939266 | — | — | — |
| write.test | RUN | 2.508282 | 21.608096 | 23.732411 | 0.002821 | 0.002878 | 0.002591 |
| write_select.test | RUN | 2.559660 | 21.680535 | 24.223668 | 0.002737 | 0.002906 | 0.002624 |
| write_at.test | RUN | 2.574654 | 29.908636 | 30.157904 | 0.003188 | 0.003201 | 0.003362 |
| write_at_select.test | RUN | 2.563074 | 29.864224 | 31.700573 | 0.003097 | 0.002952 | 0.003271 |
| any_executor.test | RUN | 1.091582 | 10.020710 | 9.082068 | 0.002860 | 0.002720 | 0.002783 |
| blocking.test | RUN | 2.943268 | 12.303769 | 19.809093 | 0.009029 | 0.007962 | 0.008863 |
| blocking_adaptation.test | RUN | 1.444885 | 5.405490 | 9.266421 | 0.004652 | 0.004613 | 0.004997 |
| context_as.test | RUN | 0.734163 | 3.847585 | 3.086051 | 0.002227 | 0.002326 | 0.002254 |
| executor.test | RUN | 0.213616 | 0.402621 | 0.625289 | 0.002098 | 0.001944 | 0.002126 |
| inline_exception_handling.test | RUN | 2.897385 | 11.672524 | 19.652478 | 0.007654 | 0.005734 | 0.005720 |
| invocable_archetype.test | RUN | 0.200382 | 0.415661 | 0.612021 | 0.001927 | 0.002183 | 0.002118 |
| mapping.test | RUN | 2.673992 | 11.976701 | 19.913790 | 0.005997 | 0.005871 | 0.006096 |
| outstanding_work.test | RUN | 1.348545 | 5.175531 | 9.124534 | 0.004840 | 0.004752 | 0.005112 |
| prefer_only.test | RUN | 0.417070 | 2.168117 | 2.082080 | 0.002139 | 0.002054 | 0.002044 |
| relationship.test | RUN | 0.871049 | 4.446868 | 7.447934 | 0.003298 | 0.003294 | 0.003321 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.002×, 1.003× | 1.000× |
| clang | 0.987× | 0.986×, 0.987× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001968s | 0.001909s | 0.001935s | byte equality observed |
| any_completion_executor_select.test | 5 | 0.001934s | 0.001913s | 0.001912s | byte equality observed |
| any_completion_handler.test | 10 | 0.001525s | 0.001525s | 0.001496s | byte equality observed |
| any_completion_handler_select.test | 9 | 0.001531s | 0.001524s | 0.001491s | byte equality observed |
| any_io_executor.test | 2 | 0.001963s | 0.001942s | 0.001910s | byte equality observed |
| any_io_executor_select.test | 4 | 0.001939s | 0.001932s | 0.001948s | byte equality observed |
| append.test | 8 | 0.001441s | 0.001445s | 0.001435s | byte equality observed |
| append_select.test | 9 | 0.001422s | 0.001402s | 0.001417s | byte equality observed |
| as_tuple.test | 7 | 0.001563s | 0.001540s | 0.001542s | byte equality observed |
| as_tuple_select.test | 6 | 0.001460s | 0.001474s | 0.001438s | byte equality observed |
| bind_allocator.test | 1 | 0.001858s | 0.001926s | 0.001893s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001651s | 0.001590s | 0.001629s | byte equality observed |
| bind_cancellation_slot.test | 9 | 0.001352s | 0.001318s | 0.001291s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001235s | 0.001234s | 0.001212s | byte equality observed |
| bind_executor.test | 1 | 0.001832s | 0.001886s | 0.001850s | byte equality observed |
| bind_executor_select.test | 1 | 0.002086s | 0.002062s | 0.002111s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001306s | 0.001276s | 0.001225s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001309s | 0.001288s | 0.001293s | byte equality observed |
| buffer.test | 10 | 0.001285s | 0.001284s | 0.001228s | byte equality observed |
| buffer_select.test | 10 | 0.001252s | 0.001239s | 0.001266s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001610s | 0.001622s | 0.001649s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001550s | 0.001567s | 0.001665s | byte equality observed |
| buffered_stream.test | 10 | 0.001598s | 0.001617s | 0.001628s | byte equality observed |
| buffered_stream_select.test | 8 | 0.001577s | 0.001661s | 0.001624s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001622s | 0.001613s | 0.001622s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001564s | 0.001588s | 0.001593s | byte equality observed |
| buffers_iterator.test | 10 | 0.001231s | 0.001242s | 0.001209s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001186s | 0.001226s | 0.001193s | byte equality observed |
| cancel_after.test | 1 | 0.003521s | 0.003508s | 0.003458s | byte equality observed |
| cancel_after_select.test | 1 | 0.003040s | 0.002984s | 0.002959s | byte equality observed |
| cancel_at.test | 1 | 0.003727s | 0.003585s | 0.003693s | byte equality observed |
| cancel_at_select.test | 1 | 0.003525s | 0.003508s | 0.003496s | byte equality observed |
| co_composed.test | 10 | 0.001224s | 0.001267s | 0.001229s | byte equality observed |
| co_composed_select.test | 10 | 0.001200s | 0.001201s | 0.001243s | byte equality observed |
| compose.test | 1 | 0.001885s | 0.001848s | 0.001912s | byte equality observed |
| compose_select.test | 1 | 0.001566s | 0.001534s | 0.001551s | byte equality observed |
| composed.test | 1 | 0.002158s | 0.002095s | 0.002243s | byte equality observed |
| composed_select.test | 1 | 0.001660s | 0.001592s | 0.001692s | byte equality observed |
| config.test | 9 | 0.001307s | 0.001383s | 0.001287s | byte equality observed |
| config_select.test | 10 | 0.001305s | 0.001317s | 0.001294s | byte equality observed |
| connect_pipe.test | 10 | 0.001351s | 0.001391s | 0.001292s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001352s | 0.001348s | 0.001355s | byte equality observed |
| consign.test | 10 | 0.001352s | 0.001352s | 0.001336s | byte equality observed |
| consign_select.test | 8 | 0.001308s | 0.001260s | 0.001315s | byte equality observed |
| deadline_timer.test | 1 | 0.002611s | 0.002675s | 0.002646s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002364s | 0.002358s | 0.002387s | byte equality observed |
| deferred.test | 10 | 0.001128s | 0.001143s | 0.001139s | byte equality observed |
| deferred_select.test | 10 | 0.001101s | 0.001108s | 0.001094s | byte equality observed |
| disposition.test | 10 | 0.001172s | 0.001177s | 0.001151s | byte equality observed |
| disposition_select.test | 10 | 0.001176s | 0.001173s | 0.001158s | byte equality observed |
| error.test | 10 | 0.001146s | 0.001153s | 0.001143s | byte equality observed |
| error_select.test | 10 | 0.001143s | 0.001155s | 0.001157s | byte equality observed |
| inline_executor.test | 10 | 0.001159s | 0.001149s | 0.001145s | byte equality observed |
| inline_executor_select.test | 10 | 0.001161s | 0.001151s | 0.001130s | byte equality observed |
| inline_or_executor.test | 10 | 0.001164s | 0.001167s | 0.001129s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001164s | 0.001167s | 0.001158s | byte equality observed |
| io_context.test | 1 | 0.002112s | 0.002089s | 0.002170s | byte equality observed |
| io_context_select.test | 1 | 0.002462s | 0.002382s | 0.002423s | byte equality observed |
| io_context_strand.test | 1 | 0.002483s | 0.002378s | 0.002498s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002218s | 0.002208s | 0.002214s | byte equality observed |
| ip_host_name.test | 10 | 0.001161s | 0.001156s | 0.001143s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001128s | 0.001127s | 0.001121s | byte equality observed |
| ip_icmp.test | 10 | 0.001172s | 0.001167s | 0.001149s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001170s | 0.001168s | 0.001144s | byte equality observed |
| ip_multicast.test | 10 | 0.001259s | 0.001240s | 0.001247s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001232s | 0.001229s | 0.001212s | byte equality observed |
| ip_tcp.test | 10 | 0.001743s | 0.001739s | 0.001727s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001670s | 0.001661s | 0.001663s | byte equality observed |
| ip_udp.test | 10 | 0.001278s | 0.001280s | 0.001255s | byte equality observed |
| ip_udp_select.test | 10 | 0.001257s | 0.001336s | 0.001239s | byte equality observed |
| ip_unicast.test | 10 | 0.001221s | 0.001322s | 0.001214s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001202s | 0.001294s | 0.001189s | byte equality observed |
| ip_v6_only.test | 10 | 0.001222s | 0.001326s | 0.001215s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001203s | 0.001314s | 0.001184s | byte equality observed |
| is_read_buffered.test | 10 | 0.001126s | 0.001204s | 0.001115s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001127s | 0.001218s | 0.001167s | byte equality observed |
| is_write_buffered.test | 10 | 0.001206s | 0.001223s | 0.001228s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001245s | 0.001225s | 0.001193s | byte equality observed |
| prepend.test | 10 | 0.001327s | 0.001307s | 0.001346s | byte equality observed |
| prepend_select.test | 10 | 0.001315s | 0.001288s | 0.001297s | byte equality observed |
| read.test | 10 | 0.001824s | 0.001723s | 0.001711s | byte equality observed |
| read_at.test | 9 | 0.002169s | 0.002270s | 0.002154s | byte equality observed |
| read_at_select.test | 9 | 0.002174s | 0.002162s | 0.002131s | byte equality observed |
| read_select.test | 10 | 0.001785s | 0.001810s | 0.001746s | byte equality observed |
| read_until.test | 10 | 0.001492s | 0.001445s | 0.001415s | byte equality observed |
| read_until_select.test | 10 | 0.001473s | 0.001444s | 0.001478s | byte equality observed |
| recycling_allocator.test | 10 | 0.001224s | 0.001258s | 0.001233s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001251s | 0.001240s | 0.001235s | byte equality observed |
| signal_set.test | 10 | 0.001259s | 0.001235s | 0.001278s | byte equality observed |
| signal_set_select.test | 10 | 0.001308s | 0.001290s | 0.001235s | byte equality observed |
| socket_base.test | 10 | 0.001390s | 0.001437s | 0.001397s | byte equality observed |
| socket_base_select.test | 10 | 0.001441s | 0.001367s | 0.001403s | byte equality observed |
| spawn.test | 10 | 0.001504s | 0.001463s | 0.001529s | byte equality observed |
| spawn_select.test | 10 | 0.001484s | 0.001457s | 0.001497s | byte equality observed |
| static_thread_pool.test | 10 | 0.001229s | 0.001273s | 0.001235s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001196s | 0.001172s | 0.001184s | byte equality observed |
| strand.test | 1 | 0.002254s | 0.002183s | 0.002242s | byte equality observed |
| strand_select.test | 1 | 0.001882s | 0.001922s | 0.001886s | byte equality observed |
| streambuf.test | 10 | 0.001238s | 0.001236s | 0.001234s | byte equality observed |
| streambuf_select.test | 10 | 0.001254s | 0.001241s | 0.001252s | byte equality observed |
| thread_pool.test | 8 | 0.002902s | 0.002864s | 0.002888s | byte equality observed |
| thread_pool_select.test | 8 | 0.002913s | 0.002811s | 0.002860s | byte equality observed |
| write.test | 10 | 0.001860s | 0.001791s | 0.001756s | byte equality observed |
| write_at.test | 10 | 0.001977s | 0.002022s | 0.001849s | byte equality observed |
| write_at_select.test | 10 | 0.001973s | 0.001956s | 0.001884s | byte equality observed |
| write_select.test | 10 | 0.001770s | 0.001861s | 0.001732s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
