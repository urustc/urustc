# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.611721 | 3.476610 | 3.037617 | 0.001802 | 0.001730 | 0.001830 |
| any_completion_executor_select.test | RUN | 0.615308 | 3.519317 | 3.216055 | 0.001620 | 0.001607 | 0.001539 |
| any_completion_handler.test | RUN | 0.595555 | 3.171364 | 2.793001 | 0.001436 | 0.001521 | 0.001576 |
| any_completion_handler_select.test | RUN | 0.621053 | 3.230463 | 2.961157 | 0.001410 | 0.001564 | 0.001375 |
| any_io_executor.test | RUN | 0.635971 | 3.745687 | 3.318972 | 0.001596 | 0.001785 | 0.002088 |
| any_io_executor_select.test | RUN | 0.650392 | 3.710844 | 3.428713 | 0.001364 | 0.001519 | 0.001563 |
| append.test | RUN | 0.502736 | 3.024967 | 2.482329 | 0.001193 | 0.001443 | 0.001496 |
| append_select.test | RUN | 0.531839 | 3.051000 | 2.510554 | 0.001386 | 0.001287 | 0.001345 |
| as_tuple.test | RUN | 0.675565 | 3.636200 | 3.520814 | 0.001436 | 0.001356 | 0.001645 |
| as_tuple_select.test | RUN | 0.680863 | 3.582695 | 3.474429 | 0.001406 | 0.001476 | 0.001397 |
| associated_allocator.test | LINK | 0.131343 | 0.285659 | 0.357678 | — | — | — |
| associated_allocator_select.test | LINK | 0.130973 | 0.287713 | 0.366168 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.144937 | 0.318384 | 0.393421 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.144406 | 0.310997 | 0.412743 | — | — | — |
| associated_executor.test | LINK | 0.213229 | 0.559876 | 0.650121 | — | — | — |
| associated_executor_select.test | LINK | 0.211874 | 0.550259 | 0.671200 | — | — | — |
| associated_immediate_executor.test | LINK | 0.198432 | 0.512846 | 0.628478 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.200427 | 0.515198 | 0.586829 | — | — | — |
| associator.test | LINK | 0.109175 | 0.245672 | 0.307839 | — | — | — |
| associator_select.test | LINK | 0.108377 | 0.245683 | 0.297627 | — | — | — |
| awaitable.test | LINK | 0.107775 | 0.239447 | 0.300116 | — | — | — |
| awaitable_select.test | LINK | 0.107919 | 0.245899 | 0.293028 | — | — | — |
| basic_datagram_socket.test | LINK | 0.332448 | 0.766756 | 1.137817 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.340648 | 0.789928 | 1.162463 | — | — | — |
| basic_deadline_timer.test | LINK | 0.400402 | 0.915897 | 1.318914 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.405752 | 0.930356 | 1.343300 | — | — | — |
| basic_file.test | LINK | 0.111077 | 0.244549 | 0.301195 | — | — | — |
| basic_file_select.test | LINK | 0.107222 | 0.243047 | 0.299294 | — | — | — |
| basic_random_access_file.test | LINK | 0.109888 | 0.240760 | 0.302027 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.107435 | 0.243742 | 0.295155 | — | — | — |
| basic_raw_socket.test | LINK | 0.339668 | 0.780892 | 1.129330 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.342494 | 0.804116 | 1.167130 | — | — | — |
| basic_readable_pipe.test | LINK | 0.323474 | 0.746824 | 0.983466 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.336618 | 0.793263 | 1.180626 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.338499 | 0.788521 | 1.141134 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.342062 | 0.802697 | 1.162191 | — | — | — |
| basic_signal_set.test | LINK | 0.311437 | 0.722119 | 0.893164 | — | — | — |
| basic_signal_set_select.test | LINK | 0.320870 | 0.763376 | 1.106351 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.337913 | 0.784895 | 1.148370 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.340788 | 0.803461 | 1.170843 | — | — | — |
| basic_stream_file.test | LINK | 0.103928 | 0.241534 | 0.306226 | — | — | — |
| basic_stream_file_select.test | LINK | 0.107575 | 0.247298 | 0.306641 | — | — | — |
| basic_stream_socket.test | LINK | 0.333608 | 0.780768 | 1.142591 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.344801 | 0.800703 | 1.177894 | — | — | — |
| basic_streambuf.test | LINK | 0.163876 | 0.353987 | 0.439354 | — | — | — |
| basic_streambuf_select.test | LINK | 0.165598 | 0.354441 | 0.437461 | — | — | — |
| basic_waitable_timer.test | LINK | 0.316845 | 0.737973 | 1.062913 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.320962 | 0.754495 | 1.086423 | — | — | — |
| basic_writable_pipe.test | LINK | 0.323072 | 0.744566 | 0.996931 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.335243 | 0.790750 | 1.199556 | — | — | — |
| bind_allocator.test | RUN | 0.563117 | 3.024303 | 2.692745 | 0.001724 | 0.001964 | 0.001798 |
| bind_allocator_select.test | RUN | 0.572684 | 3.048176 | 2.689809 | 0.001336 | 0.001262 | 0.001171 |
| bind_cancellation_slot.test | RUN | 0.573751 | 3.098353 | 2.784191 | 0.000975 | 0.001034 | 0.001016 |
| bind_cancellation_slot_select.test | RUN | 0.592026 | 3.042302 | 2.669330 | 0.000960 | 0.000978 | 0.000982 |
| bind_executor.test | RUN | 0.389656 | 2.102148 | 1.728811 | 0.001699 | 0.001670 | 0.001689 |
| bind_executor_select.test | RUN | 0.396729 | 2.115178 | 1.706244 | 0.001545 | 0.001536 | 0.001532 |
| bind_immediate_executor.test | RUN | 0.293986 | 1.734929 | 1.089736 | 0.000989 | 0.001009 | 0.000993 |
| bind_immediate_executor_select.test | RUN | 0.300451 | 1.700248 | 1.196451 | 0.000947 | 0.000962 | 0.000992 |
| buffer.test | RUN | 0.191645 | 0.710005 | 0.648586 | 0.000951 | 0.000883 | 0.000948 |
| buffer_select.test | RUN | 0.192532 | 0.709022 | 0.639040 | 0.000959 | 0.000950 | 0.000961 |
| buffer_registration.test | LINK | 0.135357 | 0.349233 | 0.373584 | — | — | — |
| buffer_registration_select.test | LINK | 0.135362 | 0.349300 | 0.377229 | — | — | — |
| buffered_read_stream.test | RUN | 0.674791 | 4.709836 | 3.865502 | 0.001214 | 0.001478 | 0.001578 |
| buffered_read_stream_select.test | RUN | 0.685665 | 4.695873 | 3.744849 | 0.001208 | 0.001552 | 0.001732 |
| buffered_stream.test | RUN | 0.989238 | 7.433724 | 6.912774 | 0.001812 | 0.001650 | 0.001640 |
| buffered_stream_select.test | RUN | 0.993566 | 7.490166 | 6.672239 | 0.001596 | 0.001677 | 0.001646 |
| buffered_write_stream.test | RUN | 1.166050 | 6.423985 | 6.018960 | 0.001693 | 0.001809 | 0.001736 |
| buffered_write_stream_select.test | RUN | 1.179245 | 6.474551 | 5.733684 | 0.001684 | 0.001718 | 0.001700 |
| buffers_iterator.test | RUN | 0.292597 | 0.560359 | 0.903443 | 0.001212 | 0.001186 | 0.001236 |
| buffers_iterator_select.test | RUN | 0.290338 | 0.551417 | 0.905595 | 0.001182 | 0.001193 | 0.001161 |
| cancel_after.test | RUN | 0.906649 | 5.030187 | 4.188179 | 0.003233 | 0.003629 | 0.004030 |
| cancel_after_select.test | RUN | 0.908290 | 4.960446 | 4.203232 | 0.002736 | 0.003358 | 0.003561 |
| cancel_at.test | RUN | 0.796852 | 4.444043 | 4.145236 | 0.002949 | 0.003029 | 0.002893 |
| cancel_at_select.test | RUN | 0.787305 | 4.409863 | 4.071133 | 0.002713 | 0.002932 | 0.003264 |
| cancellation_signal.test | LINK | 0.095074 | 0.201569 | 0.258019 | — | — | — |
| cancellation_signal_select.test | LINK | 0.094231 | 0.206496 | 0.317338 | — | — | — |
| cancellation_state.test | LINK | 0.118768 | 0.203720 | 0.317567 | — | — | — |
| cancellation_state_select.test | LINK | 0.118105 | 0.205302 | 0.375777 | — | — | — |
| cancellation_type.test | LINK | 0.107172 | 0.160171 | 0.302262 | — | — | — |
| cancellation_type_select.test | LINK | 0.107215 | 0.161567 | 0.299371 | — | — | — |
| co_composed.test | RUN | 0.105198 | 0.160112 | 0.300604 | 0.001313 | 0.000904 | 0.001422 |
| co_composed_select.test | RUN | 0.104404 | 0.165871 | 0.303540 | 0.001330 | 0.001396 | 0.001244 |
| co_spawn.test | LINK | 0.104270 | 0.238996 | 0.295552 | — | — | — |
| co_spawn_select.test | LINK | 0.105715 | 0.244299 | 0.299063 | — | — | — |
| completion_condition.test | LINK | 0.141785 | 0.374167 | 0.406942 | — | — | — |
| completion_condition_select.test | LINK | 0.137599 | 0.371150 | 0.408213 | — | — | — |
| compose.test | RUN | 0.714179 | 3.816983 | 3.470309 | 0.002010 | 0.001738 | 0.002013 |
| compose_select.test | RUN | 0.709685 | 3.743366 | 3.455763 | 0.001623 | 0.001623 | 0.001893 |
| composed.test | RUN | 0.667766 | 3.759768 | 3.396036 | 0.001538 | 0.001490 | 0.001550 |
| composed_select.test | RUN | 0.683277 | 3.686178 | 3.357448 | 0.001318 | 0.001540 | 0.001495 |
| config.test | RUN | 0.349466 | 2.442873 | 1.505371 | 0.001393 | 0.001344 | 0.001450 |
| config_select.test | RUN | 0.374637 | 2.565092 | 1.664215 | 0.001410 | 0.001358 | 0.001425 |
| connect.test | LINK | 1.271262 | 8.078690 | 7.123973 | — | — | — |
| connect_select.test | LINK | 1.290030 | 8.066897 | 7.152689 | — | — | — |
| connect_pipe.test | RUN | 0.601491 | 3.021975 | 2.668526 | 0.001544 | 0.001347 | 0.001645 |
| connect_pipe_select.test | RUN | 0.620136 | 3.139367 | 2.846997 | 0.001230 | 0.001309 | 0.001583 |
| consign.test | RUN | 0.520752 | 2.989242 | 2.466071 | 0.001355 | 0.001319 | 0.001370 |
| consign_select.test | RUN | 0.521678 | 3.013796 | 2.460522 | 0.001233 | 0.001314 | 0.001383 |
| coroutine.test | LINK | 0.114597 | 0.289481 | 0.331672 | — | — | — |
| coroutine_select.test | LINK | 0.118533 | 0.286204 | 0.327471 | — | — | — |
| deadline_timer.test | RUN | 0.761653 | 3.897237 | 3.468893 | 0.002544 | 0.003079 | 0.003445 |
| deadline_timer_select.test | RUN | 0.764239 | 3.859344 | 3.452672 | 0.002504 | 0.003005 | 0.002384 |
| deferred.test | RUN | 0.116412 | 0.260683 | 0.321066 | 0.001353 | 0.001373 | 0.001245 |
| deferred_select.test | RUN | 0.119593 | 0.264877 | 0.322127 | 0.001221 | 0.001294 | 0.001204 |
| detached.test | LINK | 0.128915 | 0.291492 | 0.362203 | — | — | — |
| detached_select.test | LINK | 0.135315 | 0.295774 | 0.363272 | — | — | — |
| disposition.test | RUN | 0.182214 | 0.714291 | 0.672713 | 0.000998 | 0.001307 | 0.001348 |
| disposition_select.test | RUN | 0.152157 | 0.701572 | 0.672724 | 0.000913 | 0.001241 | 0.001489 |
| error.test | RUN | 0.119758 | 0.678973 | 0.599900 | 0.000952 | 0.001330 | 0.001306 |
| error_select.test | RUN | 0.117524 | 0.679172 | 0.598051 | 0.000937 | 0.001276 | 0.001329 |
| file_base.test | LINK | 0.147862 | 0.555576 | 0.660967 | — | — | — |
| file_base_select.test | LINK | 0.144421 | 0.556818 | 0.603009 | — | — | — |
| fwd_first.test | LINK | 0.341476 | 0.931498 | 1.190061 | — | — | — |
| fwd_last.test | LINK | 0.338302 | 0.813375 | 1.185498 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.124001 | 0.320907 | 0.418635 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.125981 | 0.323416 | 0.420961 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.566095 | 3.011112 | 2.498809 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.559220 | 3.117937 | 2.476953 | — | — | — |
| generic_raw_protocol.test | LINK | 0.571530 | 3.018286 | 2.466758 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.565913 | 3.118415 | 2.444809 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.492521 | 2.571591 | 2.107635 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.487483 | 2.601142 | 2.099806 | — | — | — |
| generic_stream_protocol.test | LINK | 0.519301 | 2.760411 | 2.289819 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.516461 | 2.825471 | 2.290164 | — | — | — |
| high_resolution_timer.test | LINK | 0.213654 | 0.483424 | 0.659332 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.219578 | 0.499183 | 0.680036 | — | — | — |
| immediate.test | LINK | 0.147191 | 0.375289 | 0.410820 | — | — | — |
| immediate_select.test | LINK | 0.148484 | 0.373771 | 0.410751 | — | — | — |
| inline_executor.test | RUN | 0.182866 | 0.588217 | 0.614756 | 0.000929 | 0.001040 | 0.000897 |
| inline_executor_select.test | RUN | 0.177775 | 0.583802 | 0.615742 | 0.000983 | 0.000976 | 0.000965 |
| inline_or_executor.test | RUN | 0.314537 | 1.779888 | 1.221224 | 0.000966 | 0.000989 | 0.000980 |
| inline_or_executor_select.test | RUN | 0.321623 | 1.815629 | 1.317189 | 0.000933 | 0.001051 | 0.000926 |
| io_context.test | RUN | 0.464180 | 2.726000 | 2.169401 | 0.002000 | 0.002014 | 0.002013 |
| io_context_select.test | RUN | 0.470890 | 2.682767 | 2.145559 | 0.001580 | 0.001922 | 0.001744 |
| io_context_strand.test | RUN | 0.421961 | 2.309429 | 1.874956 | 0.001744 | 0.001688 | 0.001886 |
| io_context_strand_select.test | RUN | 0.426552 | 2.265910 | 1.860105 | 0.001505 | 0.001730 | 0.001666 |
| ip_address.test | LINK | 0.151932 | 0.520832 | 0.520074 | — | — | — |
| ip_address_select.test | LINK | 0.151498 | 0.518790 | 0.520003 | — | — | — |
| ip_address_v4.test | LINK | 0.155331 | 0.545557 | 0.697623 | — | — | — |
| ip_address_v4_select.test | LINK | 0.153778 | 0.548354 | 0.694318 | — | — | — |
| ip_address_v6.test | LINK | 0.203422 | 0.723599 | 1.134061 | — | — | — |
| ip_address_v6_select.test | LINK | 0.204154 | 0.720422 | 1.124607 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.132874 | 0.341792 | 0.719926 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.132939 | 0.340874 | 0.714335 | — | — | — |
| ip_basic_resolver.test | LINK | 0.215563 | 0.496646 | 1.073678 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.220398 | 0.508297 | 1.092917 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.071345 | 0.218147 | 0.297483 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.072592 | 0.164395 | 0.295831 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.134241 | 0.422561 | 0.692758 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.131698 | 0.493509 | 0.687124 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.125992 | 0.479281 | 0.671721 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.123849 | 0.490811 | 0.671143 | — | — | — |
| ip_host_name.test | RUN | 0.133849 | 0.658808 | 0.756452 | 0.000892 | 0.001420 | 0.001177 |
| ip_host_name_select.test | RUN | 0.134072 | 0.658569 | 0.756981 | 0.000857 | 0.001316 | 0.001111 |
| ip_icmp.test | RUN | 0.697324 | 6.495239 | 5.115883 | 0.000913 | 0.001386 | 0.001152 |
| ip_icmp_select.test | RUN | 0.696381 | 6.603218 | 4.987532 | 0.000964 | 0.001375 | 0.001345 |
| ip_multicast.test | RUN | 0.404771 | 3.181577 | 2.838964 | 0.001030 | 0.001476 | 0.001410 |
| ip_multicast_select.test | RUN | 0.412147 | 3.174765 | 2.795942 | 0.000970 | 0.001475 | 0.001506 |
| ip_resolver_query_base.test | LINK | 0.084093 | 0.265906 | 0.318971 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.082581 | 0.264198 | 0.313776 | — | — | — |
| ip_tcp.test | RUN | 1.054526 | 9.631362 | 7.900384 | 0.001283 | 0.001797 | 0.002066 |
| ip_tcp_select.test | RUN | 1.055116 | 9.941283 | 7.662314 | 0.001272 | 0.001912 | 0.001936 |
| ip_udp.test | RUN | 0.747567 | 6.788079 | 5.390392 | 0.001162 | 0.001597 | 0.001417 |
| ip_udp_select.test | RUN | 0.739429 | 6.977306 | 5.263550 | 0.001138 | 0.001536 | 0.001467 |
| ip_unicast.test | RUN | 0.364378 | 2.909865 | 2.505345 | 0.000993 | 0.001390 | 0.001547 |
| ip_unicast_select.test | RUN | 0.364452 | 2.950691 | 2.487138 | 0.000974 | 0.001544 | 0.001248 |
| ip_v6_only.test | RUN | 0.373051 | 3.036692 | 2.620331 | 0.001022 | 0.001408 | 0.001244 |
| ip_v6_only_select.test | RUN | 0.380903 | 3.091356 | 2.595753 | 0.000893 | 0.001379 | 0.001324 |
| is_read_buffered.test | RUN | 0.254215 | 0.884101 | 1.341924 | 0.000894 | 0.001478 | 0.001301 |
| is_read_buffered_select.test | RUN | 0.258246 | 0.905896 | 1.368919 | 0.000879 | 0.001490 | 0.001280 |
| is_write_buffered.test | RUN | 0.253235 | 0.879666 | 1.290352 | 0.000907 | 0.001361 | 0.001218 |
| is_write_buffered_select.test | RUN | 0.259387 | 0.907658 | 1.317157 | 0.000931 | 0.001417 | 0.001216 |
| local_basic_endpoint.test | LINK | 0.126832 | 0.479315 | 0.671342 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.125306 | 0.486280 | 0.670106 | — | — | — |
| local_connect_pair.test | LINK | 0.345588 | 2.955533 | 2.349863 | — | — | — |
| local_connect_pair_select.test | LINK | 0.349358 | 2.909975 | 2.343652 | — | — | — |
| local_datagram_protocol.test | LINK | 0.479613 | 3.893964 | 3.327195 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.483688 | 3.932381 | 3.245678 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.492244 | 3.825684 | 3.288017 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.487989 | 3.842421 | 3.293052 | — | — | — |
| local_stream_protocol.test | LINK | 0.450285 | 3.613966 | 3.128317 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.457797 | 3.639840 | 3.100771 | — | — | — |
| placeholders.test | LINK | 0.078139 | 0.263141 | 0.323252 | — | — | — |
| placeholders_select.test | LINK | 0.079072 | 0.264849 | 0.320646 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.221895 | 0.740835 | 0.982453 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.226581 | 0.778141 | 1.201760 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.217256 | 0.738434 | 0.975721 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.226644 | 0.777208 | 1.193073 | — | — | — |
| posix_descriptor_base.test | LINK | 0.085784 | 0.275873 | 0.322743 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.083311 | 0.275934 | 0.323325 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.458235 | 3.676151 | 3.130348 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.465847 | 3.716373 | 3.164972 | — | — | — |
| prepend.test | RUN | 0.509729 | 2.954442 | 2.440273 | 0.001292 | 0.001495 | 0.001254 |
| prepend_select.test | RUN | 0.516249 | 3.041607 | 2.454578 | 0.001124 | 0.001403 | 0.001313 |
| random_access_file.test | LINK | 0.297490 | 0.669204 | 0.802926 | — | — | — |
| random_access_file_select.test | LINK | 0.312798 | 0.707279 | 1.007196 | — | — | — |
| read.test | RUN | 2.812892 | 18.866286 | 14.356209 | 0.002180 | 0.001900 | 0.002044 |
| read_select.test | RUN | 2.804746 | 18.770335 | 14.485165 | 0.001806 | 0.001800 | 0.001858 |
| read_at.test | RUN | 2.745770 | 24.926257 | 19.315395 | 0.002158 | 0.002315 | 0.002188 |
| read_at_select.test | RUN | 2.751902 | 24.917993 | 19.437054 | 0.002163 | 0.002665 | 0.002078 |
| read_until.test | RUN | 1.173471 | 7.343315 | 5.317147 | 0.001530 | 0.001610 | 0.001455 |
| read_until_select.test | RUN | 1.187891 | 7.427410 | 5.479564 | 0.001532 | 0.001658 | 0.001541 |
| readable_pipe.test | LINK | 0.550818 | 3.059026 | 2.475705 | — | — | — |
| readable_pipe_select.test | LINK | 0.567072 | 3.187099 | 2.603219 | — | — | — |
| recycling_allocator.test | RUN | 0.162082 | 0.428715 | 0.478918 | 0.001242 | 0.001383 | 0.001321 |
| recycling_allocator_select.test | RUN | 0.161699 | 0.424938 | 0.476646 | 0.001162 | 0.001324 | 0.001193 |
| redirect_disposition.test | LINK | 0.721199 | 4.266707 | 3.800331 | — | — | — |
| redirect_disposition_select.test | LINK | 0.730988 | 4.204436 | 3.773038 | — | — | — |
| redirect_error.test | LINK | 0.648403 | 3.524120 | 3.301058 | — | — | — |
| redirect_error_select.test | LINK | 0.657735 | 3.515252 | 3.296075 | — | — | — |
| registered_buffer.test | LINK | 0.155785 | 0.345099 | 0.438529 | — | — | — |
| registered_buffer_select.test | LINK | 0.154912 | 0.341106 | 0.451086 | — | — | — |
| signal_set.test | RUN | 0.527616 | 2.988085 | 2.332912 | 0.001275 | 0.001294 | 0.001263 |
| signal_set_select.test | RUN | 0.556542 | 3.092388 | 2.539299 | 0.001236 | 0.001370 | 0.001248 |
| signal_set_base.test | LINK | 0.123120 | 0.267457 | 0.315035 | — | — | — |
| signal_set_base_select.test | LINK | 0.121658 | 0.270259 | 0.318623 | — | — | — |
| socket_base.test | RUN | 0.682531 | 4.328413 | 3.543713 | 0.001439 | 0.001640 | 0.001588 |
| socket_base_select.test | RUN | 0.692028 | 4.218063 | 3.524877 | 0.001305 | 0.001621 | 0.001517 |
| spawn.test | RUN | 1.133393 | 7.245340 | 6.124774 | 0.001493 | 0.001789 | 0.001663 |
| spawn_select.test | RUN | 1.156064 | 7.229571 | 6.133825 | 0.001439 | 0.001785 | 0.001525 |
| static_thread_pool.test | RUN | 0.282944 | 0.654893 | 0.788512 | 0.001186 | 0.001386 | 0.001372 |
| static_thread_pool_select.test | RUN | 0.295751 | 0.704423 | 1.017271 | 0.001127 | 0.001265 | 0.001218 |
| steady_timer.test | LINK | 0.317641 | 0.733284 | 1.116358 | — | — | — |
| steady_timer_select.test | LINK | 0.320975 | 0.758536 | 1.124382 | — | — | — |
| strand.test | RUN | 0.720857 | 4.039204 | 3.621569 | 0.002084 | 0.002106 | 0.002123 |
| strand_select.test | RUN | 0.743427 | 4.002360 | 3.529630 | 0.001598 | 0.002027 | 0.001943 |
| stream_file.test | LINK | 0.297837 | 0.656644 | 0.836453 | — | — | — |
| stream_file_select.test | LINK | 0.308252 | 0.669889 | 1.034388 | — | — | — |
| streambuf.test | RUN | 0.190099 | 0.384939 | 0.567574 | 0.000947 | 0.000970 | 0.001194 |
| streambuf_select.test | RUN | 0.178790 | 0.371928 | 0.567415 | 0.000922 | 0.000881 | 0.001234 |
| system_timer.test | LINK | 0.455950 | 2.555359 | 2.177579 | — | — | — |
| system_timer_select.test | LINK | 0.461111 | 2.517848 | 2.069928 | — | — | — |
| system_context.test | LINK | 0.193769 | 0.435900 | 0.486646 | — | — | — |
| system_context_select.test | LINK | 0.199965 | 0.457972 | 0.602739 | — | — | — |
| system_executor.test | LINK | 0.262617 | 1.454035 | 0.979744 | — | — | — |
| system_executor_select.test | LINK | 0.270705 | 1.412645 | 1.088629 | — | — | — |
| this_coro.test | LINK | 0.070311 | 0.161598 | 0.190082 | — | — | — |
| this_coro_select.test | LINK | 0.070121 | 0.162567 | 0.188984 | — | — | — |
| thread_pool.test | RUN | 0.316912 | 1.870100 | 1.274135 | 0.001593 | 0.001702 | 0.001628 |
| thread_pool_select.test | RUN | 0.323243 | 1.879743 | 1.380198 | 0.001507 | 0.001601 | 0.001679 |
| time_traits.test | LINK | 0.162582 | 0.399022 | 0.387489 | — | — | — |
| time_traits_select.test | LINK | 0.161026 | 0.394231 | 0.387007 | — | — | — |
| ts_buffer.test | LINK | 0.156779 | 0.535949 | 0.410987 | — | — | — |
| ts_buffer_select.test | LINK | 0.157527 | 0.567069 | 0.414316 | — | — | — |
| ts_executor.test | LINK | 0.224552 | 0.784257 | 0.649309 | — | — | — |
| ts_executor_select.test | LINK | 0.232686 | 0.853429 | 0.781394 | — | — | — |
| ts_internet.test | LINK | 0.250903 | 0.871553 | 1.092576 | — | — | — |
| ts_internet_select.test | LINK | 0.250708 | 0.881615 | 1.205672 | — | — | — |
| ts_io_context.test | LINK | 0.198682 | 0.658921 | 0.794007 | — | — | — |
| ts_io_context_select.test | LINK | 0.208134 | 0.709240 | 0.995881 | — | — | — |
| ts_net.test | LINK | 0.294035 | 1.037962 | 1.597188 | — | — | — |
| ts_net_select.test | LINK | 0.301870 | 1.046651 | 1.619972 | — | — | — |
| ts_netfwd.test | LINK | 0.295014 | 1.044021 | 1.596510 | — | — | — |
| ts_netfwd_select.test | LINK | 0.300350 | 1.065813 | 1.629570 | — | — | — |
| ts_socket.test | LINK | 0.245650 | 0.815668 | 1.228823 | — | — | — |
| ts_socket_select.test | LINK | 0.250581 | 0.828654 | 1.233013 | — | — | — |
| ts_timer.test | LINK | 0.218884 | 0.725673 | 1.067766 | — | — | — |
| ts_timer_select.test | LINK | 0.220520 | 0.753736 | 1.081230 | — | — | — |
| use_awaitable.test | LINK | 0.074017 | 0.238638 | 0.295198 | — | — | — |
| use_awaitable_select.test | LINK | 0.072295 | 0.241267 | 0.296276 | — | — | — |
| wait_traits.test | LINK | 0.074838 | 0.240974 | 0.297936 | — | — | — |
| wait_traits_select.test | LINK | 0.072839 | 0.240501 | 0.295830 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.073914 | 0.242665 | 0.291913 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.071780 | 0.239616 | 0.292303 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.074080 | 0.239248 | 0.298596 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.072039 | 0.243096 | 0.299962 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.073889 | 0.240247 | 0.289385 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.072807 | 0.240126 | 0.297587 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.074244 | 0.243831 | 0.299227 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.073145 | 0.238026 | 0.303219 | — | — | — |
| windows_object_handle.test | LINK | 0.205888 | 0.664382 | 0.805599 | — | — | — |
| windows_object_handle_select.test | LINK | 0.210981 | 0.713797 | 1.014133 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.210145 | 0.700241 | 0.876092 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.221018 | 0.747733 | 1.088160 | — | — | — |
| windows_random_access_handle.test | LINK | 0.206893 | 0.674931 | 0.803701 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.210057 | 0.708811 | 1.010017 | — | — | — |
| windows_stream_handle.test | LINK | 0.204403 | 0.667361 | 0.806952 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.211731 | 0.710960 | 1.009309 | — | — | — |
| writable_pipe.test | LINK | 0.385690 | 2.972865 | 2.540672 | — | — | — |
| writable_pipe_select.test | LINK | 0.422616 | 3.083647 | 2.689349 | — | — | — |
| write.test | RUN | 2.707359 | 15.629674 | 13.859543 | 0.002004 | 0.001700 | 0.001728 |
| write_select.test | RUN | 2.722524 | 15.641029 | 13.926288 | 0.001896 | 0.001940 | 0.001608 |
| write_at.test | RUN | 2.673017 | 20.867592 | 17.468288 | 0.002205 | 0.001912 | 0.001888 |
| write_at_select.test | RUN | 2.696648 | 20.892254 | 17.738173 | 0.002124 | 0.002180 | 0.002010 |
| any_executor.test | RUN | 0.880560 | 6.952693 | 5.872414 | 0.001678 | 0.001929 | 0.002191 |
| blocking.test | RUN | 1.555382 | 9.175855 | 11.724382 | 0.003214 | 0.003434 | 0.003321 |
| blocking_adaptation.test | RUN | 0.782323 | 3.840928 | 5.156586 | 0.001998 | 0.002158 | 0.002183 |
| context_as.test | RUN | 0.460292 | 2.647471 | 1.795132 | 0.001578 | 0.001484 | 0.001364 |
| executor.test | RUN | 0.115030 | 0.251193 | 0.307455 | 0.001130 | 0.001400 | 0.001261 |
| inline_exception_handling.test | RUN | 1.433992 | 8.541760 | 11.792807 | 0.002283 | 0.002304 | 0.002599 |
| invocable_archetype.test | RUN | 0.108554 | 0.250500 | 0.316638 | 0.001250 | 0.001337 | 0.001252 |
| mapping.test | RUN | 1.571836 | 8.192479 | 10.915689 | 0.002364 | 0.002364 | 0.002437 |
| outstanding_work.test | RUN | 0.728420 | 3.621695 | 4.951358 | 0.002073 | 0.002230 | 0.002095 |
| prefer_only.test | RUN | 0.251131 | 1.444639 | 1.098419 | 0.001297 | 0.001283 | 0.001225 |
| relationship.test | RUN | 0.582827 | 3.518395 | 5.113857 | 0.001478 | 0.002234 | 0.002134 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.997×, 0.983× | 1.002× |
| clang | 0.995× | 0.999×, 0.991× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 5 | 0.001230s | 0.001257s | 0.001243s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001207s | 0.001234s | 0.001246s | byte equality observed |
| any_completion_handler.test | 10 | 0.001014s | 0.001028s | 0.001016s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001011s | 0.001040s | 0.001017s | byte equality observed |
| any_io_executor.test | 8 | 0.001200s | 0.001237s | 0.001230s | byte equality observed |
| any_io_executor_select.test | 5 | 0.001200s | 0.001250s | 0.001261s | byte equality observed |
| append.test | 10 | 0.000973s | 0.000976s | 0.000980s | byte equality observed |
| append_select.test | 10 | 0.000970s | 0.000974s | 0.000955s | byte equality observed |
| as_tuple.test | 10 | 0.001023s | 0.001054s | 0.001024s | byte equality observed |
| as_tuple_select.test | 7 | 0.000986s | 0.000974s | 0.000975s | byte equality observed |
| bind_allocator.test | 1 | 0.001502s | 0.001502s | 0.001497s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001174s | 0.001166s | 0.001162s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000896s | 0.000911s | 0.000913s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000816s | 0.000824s | 0.000816s | byte equality observed |
| bind_executor.test | 1 | 0.001479s | 0.001540s | 0.001466s | byte equality observed |
| bind_executor_select.test | 1 | 0.001806s | 0.001793s | 0.001701s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000935s | 0.000920s | 0.000927s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000870s | 0.000919s | 0.000863s | byte equality observed |
| buffer.test | 10 | 0.000849s | 0.000820s | 0.000823s | byte equality observed |
| buffer_select.test | 10 | 0.000815s | 0.000833s | 0.000826s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001033s | 0.001044s | 0.001014s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001010s | 0.001002s | 0.001017s | byte equality observed |
| buffered_stream.test | 10 | 0.001027s | 0.001016s | 0.001003s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001018s | 0.001058s | 0.000991s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001034s | 0.000984s | 0.000993s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001005s | 0.000990s | 0.001006s | byte equality observed |
| buffers_iterator.test | 10 | 0.000833s | 0.000795s | 0.000814s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000811s | 0.000769s | 0.000789s | byte equality observed |
| cancel_after.test | 1 | 0.003420s | 0.003364s | 0.003366s | byte equality observed |
| cancel_after_select.test | 1 | 0.002826s | 0.002822s | 0.002771s | byte equality observed |
| cancel_at.test | 1 | 0.003567s | 0.003686s | 0.003398s | byte equality observed |
| cancel_at_select.test | 1 | 0.003463s | 0.003612s | 0.003350s | byte equality observed |
| co_composed.test | 10 | 0.000902s | 0.000844s | 0.000862s | byte equality observed |
| co_composed_select.test | 10 | 0.000847s | 0.000785s | 0.000823s | byte equality observed |
| compose.test | 1 | 0.001570s | 0.001613s | 0.001456s | byte equality observed |
| compose_select.test | 1 | 0.001244s | 0.001257s | 0.001196s | byte equality observed |
| composed.test | 1 | 0.001818s | 0.001855s | 0.001737s | byte equality observed |
| composed_select.test | 1 | 0.001497s | 0.001395s | 0.001525s | byte equality observed |
| config.test | 10 | 0.000932s | 0.000947s | 0.000901s | byte equality observed |
| config_select.test | 10 | 0.000897s | 0.000882s | 0.000875s | byte equality observed |
| connect_pipe.test | 10 | 0.000909s | 0.000881s | 0.000873s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000913s | 0.000885s | 0.000875s | byte equality observed |
| consign.test | 10 | 0.000880s | 0.000891s | 0.000870s | byte equality observed |
| consign_select.test | 10 | 0.000853s | 0.000825s | 0.000824s | byte equality observed |
| deadline_timer.test | 1 | 0.002314s | 0.002288s | 0.002282s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002012s | 0.002002s | 0.001994s | byte equality observed |
| deferred.test | 10 | 0.000817s | 0.000819s | 0.000828s | byte equality observed |
| deferred_select.test | 10 | 0.000736s | 0.000750s | 0.000737s | byte equality observed |
| disposition.test | 10 | 0.000785s | 0.000784s | 0.000790s | byte equality observed |
| disposition_select.test | 10 | 0.000771s | 0.000785s | 0.000794s | byte equality observed |
| error.test | 10 | 0.000769s | 0.000771s | 0.000755s | byte equality observed |
| error_select.test | 10 | 0.000757s | 0.000768s | 0.000770s | byte equality observed |
| inline_executor.test | 10 | 0.000774s | 0.000778s | 0.000756s | byte equality observed |
| inline_executor_select.test | 10 | 0.000779s | 0.000782s | 0.000770s | byte equality observed |
| inline_or_executor.test | 10 | 0.000783s | 0.000789s | 0.000772s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000777s | 0.000803s | 0.000761s | byte equality observed |
| io_context.test | 1 | 0.001853s | 0.001807s | 0.001797s | byte equality observed |
| io_context_select.test | 1 | 0.002262s | 0.002209s | 0.002130s | byte equality observed |
| io_context_strand.test | 1 | 0.002131s | 0.002127s | 0.002139s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001849s | 0.001772s | 0.001795s | byte equality observed |
| ip_host_name.test | 10 | 0.000848s | 0.000856s | 0.000838s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000774s | 0.000767s | 0.000761s | byte equality observed |
| ip_icmp.test | 10 | 0.000791s | 0.000800s | 0.000766s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000780s | 0.000792s | 0.000755s | byte equality observed |
| ip_multicast.test | 10 | 0.000859s | 0.000855s | 0.000841s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000838s | 0.000837s | 0.000816s | byte equality observed |
| ip_tcp.test | 10 | 0.001060s | 0.001064s | 0.001053s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001016s | 0.001021s | 0.001011s | byte equality observed |
| ip_udp.test | 10 | 0.000864s | 0.000877s | 0.000863s | byte equality observed |
| ip_udp_select.test | 10 | 0.000860s | 0.000867s | 0.000844s | byte equality observed |
| ip_unicast.test | 10 | 0.000825s | 0.000833s | 0.000814s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000809s | 0.000817s | 0.000794s | byte equality observed |
| ip_v6_only.test | 10 | 0.000824s | 0.000832s | 0.000812s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000814s | 0.000812s | 0.000796s | byte equality observed |
| is_read_buffered.test | 10 | 0.000761s | 0.000761s | 0.000752s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000761s | 0.000747s | 0.000758s | byte equality observed |
| is_write_buffered.test | 10 | 0.000758s | 0.000745s | 0.000742s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000754s | 0.000762s | 0.000735s | byte equality observed |
| prepend.test | 10 | 0.000818s | 0.000818s | 0.000802s | byte equality observed |
| prepend_select.test | 10 | 0.000790s | 0.000824s | 0.000788s | byte equality observed |
| read.test | 10 | 0.001139s | 0.001135s | 0.001067s | byte equality observed |
| read_at.test | 10 | 0.001351s | 0.001465s | 0.001312s | byte equality observed |
| read_at_select.test | 10 | 0.001352s | 0.001465s | 0.001306s | byte equality observed |
| read_select.test | 10 | 0.001174s | 0.001151s | 0.001070s | byte equality observed |
| read_until.test | 10 | 0.000982s | 0.000973s | 0.000875s | byte equality observed |
| read_until_select.test | 10 | 0.000976s | 0.000985s | 0.000875s | byte equality observed |
| recycling_allocator.test | 10 | 0.000815s | 0.000804s | 0.000744s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000799s | 0.000790s | 0.000749s | byte equality observed |
| signal_set.test | 10 | 0.000833s | 0.000829s | 0.000821s | byte equality observed |
| signal_set_select.test | 10 | 0.000831s | 0.000841s | 0.000845s | byte equality observed |
| socket_base.test | 10 | 0.000905s | 0.000913s | 0.000931s | byte equality observed |
| socket_base_select.test | 10 | 0.000908s | 0.000906s | 0.000876s | byte equality observed |
| spawn.test | 10 | 0.000988s | 0.000972s | 0.001007s | byte equality observed |
| spawn_select.test | 10 | 0.000976s | 0.000978s | 0.001001s | byte equality observed |
| static_thread_pool.test | 10 | 0.000817s | 0.000822s | 0.000805s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000780s | 0.000787s | 0.000799s | byte equality observed |
| strand.test | 1 | 0.001804s | 0.001684s | 0.001714s | byte equality observed |
| strand_select.test | 1 | 0.001471s | 0.001458s | 0.001460s | byte equality observed |
| streambuf.test | 10 | 0.000873s | 0.000866s | 0.000895s | byte equality observed |
| streambuf_select.test | 10 | 0.000844s | 0.000835s | 0.000852s | byte equality observed |
| thread_pool.test | 10 | 0.001600s | 0.001566s | 0.001555s | byte equality observed |
| thread_pool_select.test | 10 | 0.001579s | 0.001649s | 0.001526s | byte equality observed |
| write.test | 10 | 0.001222s | 0.001195s | 0.001185s | byte equality observed |
| write_at.test | 10 | 0.001352s | 0.001303s | 0.001278s | byte equality observed |
| write_at_select.test | 10 | 0.001346s | 0.001277s | 0.001281s | byte equality observed |
| write_select.test | 10 | 0.001211s | 0.001190s | 0.001165s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
