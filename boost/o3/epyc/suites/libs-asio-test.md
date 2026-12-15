# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.615273 | 3.697630 | 3.465109 | 0.002479 | 0.002273 | 0.002333 |
| any_completion_executor_select.test | RUN | 0.632333 | 3.707107 | 3.641553 | 0.002440 | 0.002092 | 0.002380 |
| any_completion_handler.test | RUN | 0.700412 | 3.384148 | 3.232171 | 0.001888 | 0.001928 | 0.001924 |
| any_completion_handler_select.test | RUN | 0.742588 | 3.543157 | 3.475197 | 0.001912 | 0.001962 | 0.001930 |
| any_io_executor.test | RUN | 0.660263 | 4.006736 | 3.716108 | 0.002232 | 0.002319 | 0.002238 |
| any_io_executor_select.test | RUN | 0.682018 | 3.943944 | 3.982913 | 0.002300 | 0.002434 | 0.002017 |
| append.test | RUN | 0.605474 | 3.150687 | 2.803432 | 0.001772 | 0.002397 | 0.001844 |
| append_select.test | RUN | 0.628418 | 3.192341 | 2.852427 | 0.001909 | 0.001943 | 0.001720 |
| as_tuple.test | RUN | 0.787103 | 3.785759 | 3.998663 | 0.001882 | 0.001737 | 0.001882 |
| as_tuple_select.test | RUN | 0.806804 | 3.764721 | 3.936138 | 0.002021 | 0.001629 | 0.001480 |
| associated_allocator.test | LINK | 0.190512 | 0.355822 | 0.451134 | — | — | — |
| associated_allocator_select.test | LINK | 0.172216 | 0.345300 | 0.471429 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.195376 | 0.378183 | 0.506873 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.189068 | 0.390030 | 0.502681 | — | — | — |
| associated_executor.test | LINK | 0.279962 | 0.630073 | 0.792377 | — | — | — |
| associated_executor_select.test | LINK | 0.273268 | 0.647258 | 0.788413 | — | — | — |
| associated_immediate_executor.test | LINK | 0.255373 | 0.572727 | 0.708649 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.256750 | 0.594632 | 0.708351 | — | — | — |
| associator.test | LINK | 0.144727 | 0.286611 | 0.392729 | — | — | — |
| associator_select.test | LINK | 0.142018 | 0.288105 | 0.382368 | — | — | — |
| awaitable.test | LINK | 0.144993 | 0.284534 | 0.379102 | — | — | — |
| awaitable_select.test | LINK | 0.143112 | 0.277574 | 0.377993 | — | — | — |
| basic_datagram_socket.test | LINK | 0.419902 | 0.873547 | 1.448793 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.434674 | 0.909489 | 1.488261 | — | — | — |
| basic_deadline_timer.test | LINK | 0.506521 | 1.055182 | 1.639498 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.520641 | 1.077650 | 1.683832 | — | — | — |
| basic_file.test | LINK | 0.145495 | 0.298729 | 0.378181 | — | — | — |
| basic_file_select.test | LINK | 0.146367 | 0.278048 | 0.379387 | — | — | — |
| basic_random_access_file.test | LINK | 0.148191 | 0.280627 | 0.354698 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.141339 | 0.276004 | 0.391679 | — | — | — |
| basic_raw_socket.test | LINK | 0.434392 | 0.889027 | 1.429311 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.441619 | 0.905981 | 1.463753 | — | — | — |
| basic_readable_pipe.test | LINK | 0.404499 | 0.868072 | 1.256513 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.446701 | 0.917789 | 1.497385 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.445147 | 0.877012 | 1.412185 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.448276 | 0.905716 | 1.451987 | — | — | — |
| basic_signal_set.test | LINK | 0.393516 | 0.823634 | 1.126587 | — | — | — |
| basic_signal_set_select.test | LINK | 0.420138 | 0.883504 | 1.381748 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.431355 | 0.876027 | 1.473250 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.438796 | 0.901790 | 1.506757 | — | — | — |
| basic_stream_file.test | LINK | 0.140744 | 0.289877 | 0.367176 | — | — | — |
| basic_stream_file_select.test | LINK | 0.142571 | 0.302299 | 0.368431 | — | — | — |
| basic_stream_socket.test | LINK | 0.429353 | 0.885564 | 1.423845 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.432391 | 0.905122 | 1.465152 | — | — | — |
| basic_streambuf.test | LINK | 0.222815 | 0.421822 | 0.557933 | — | — | — |
| basic_streambuf_select.test | LINK | 0.217725 | 0.421605 | 0.557344 | — | — | — |
| basic_waitable_timer.test | LINK | 0.406272 | 0.833348 | 1.359014 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.399058 | 0.854593 | 1.351156 | — | — | — |
| basic_writable_pipe.test | LINK | 0.417827 | 0.842711 | 1.257924 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.446644 | 0.912123 | 1.521901 | — | — | — |
| bind_allocator.test | RUN | 0.670376 | 3.189889 | 3.146034 | 0.002239 | 0.002186 | 0.002094 |
| bind_allocator_select.test | RUN | 0.682054 | 3.283812 | 3.123191 | 0.001996 | 0.001961 | 0.002018 |
| bind_cancellation_slot.test | RUN | 0.679179 | 3.238282 | 3.173615 | 0.001533 | 0.001456 | 0.001404 |
| bind_cancellation_slot_select.test | RUN | 0.672800 | 3.274200 | 2.999131 | 0.001527 | 0.001428 | 0.001351 |
| bind_executor.test | RUN | 0.450243 | 2.248460 | 1.904616 | 0.002104 | 0.002164 | 0.002094 |
| bind_executor_select.test | RUN | 0.454234 | 2.282969 | 1.908186 | 0.001928 | 0.001935 | 0.001858 |
| bind_immediate_executor.test | RUN | 0.340193 | 1.851478 | 1.205156 | 0.001356 | 0.001360 | 0.001283 |
| bind_immediate_executor_select.test | RUN | 0.347517 | 1.820582 | 1.339558 | 0.001339 | 0.001525 | 0.001314 |
| buffer.test | RUN | 0.212745 | 0.780979 | 0.748263 | 0.001415 | 0.001294 | 0.001286 |
| buffer_select.test | RUN | 0.217691 | 0.775371 | 0.756909 | 0.001327 | 0.001314 | 0.001252 |
| buffer_registration.test | LINK | 0.184710 | 0.399123 | 0.446226 | — | — | — |
| buffer_registration_select.test | LINK | 0.187415 | 0.396681 | 0.446308 | — | — | — |
| buffered_read_stream.test | RUN | 0.733042 | 4.905240 | 4.570398 | 0.001820 | 0.002386 | 0.002238 |
| buffered_read_stream_select.test | RUN | 0.740572 | 5.091849 | 4.350469 | 0.001676 | 0.002292 | 0.002214 |
| buffered_stream.test | RUN | 1.133481 | 7.733492 | 7.638376 | 0.002433 | 0.002362 | 0.002230 |
| buffered_stream_select.test | RUN | 1.173960 | 7.762794 | 7.396736 | 0.002374 | 0.002339 | 0.002217 |
| buffered_write_stream.test | RUN | 1.218270 | 6.615204 | 6.553059 | 0.001853 | 0.002206 | 0.002248 |
| buffered_write_stream_select.test | RUN | 1.237456 | 6.630034 | 6.299330 | 0.002217 | 0.002141 | 0.002294 |
| buffers_iterator.test | RUN | 0.385973 | 0.630925 | 1.067807 | 0.001778 | 0.001816 | 0.001708 |
| buffers_iterator_select.test | RUN | 0.367516 | 0.635366 | 1.064249 | 0.001306 | 0.001828 | 0.001635 |
| cancel_after.test | RUN | 1.024634 | 5.206087 | 4.874201 | 0.003699 | 0.003880 | 0.003624 |
| cancel_after_select.test | RUN | 1.029636 | 5.148637 | 4.764380 | 0.002874 | 0.003297 | 0.002889 |
| cancel_at.test | RUN | 1.025570 | 4.617264 | 4.659672 | 0.003205 | 0.003457 | 0.003118 |
| cancel_at_select.test | RUN | 1.022963 | 4.575847 | 4.542461 | 0.003181 | 0.003252 | 0.003247 |
| cancellation_signal.test | LINK | 0.172671 | 0.238569 | 0.288454 | — | — | — |
| cancellation_signal_select.test | LINK | 0.175884 | 0.241976 | 0.287595 | — | — | — |
| cancellation_state.test | LINK | 0.188985 | 0.242273 | 0.381562 | — | — | — |
| cancellation_state_select.test | LINK | 0.185399 | 0.241265 | 0.481034 | — | — | — |
| cancellation_type.test | LINK | 0.140959 | 0.188713 | 0.390282 | — | — | — |
| cancellation_type_select.test | LINK | 0.144945 | 0.192709 | 0.367406 | — | — | — |
| co_composed.test | RUN | 0.145715 | 0.193504 | 0.388014 | 0.001587 | 0.001299 | 0.001278 |
| co_composed_select.test | RUN | 0.143686 | 0.208821 | 0.382422 | 0.001738 | 0.001641 | 0.001496 |
| co_spawn.test | LINK | 0.146354 | 0.242230 | 0.374502 | — | — | — |
| co_spawn_select.test | LINK | 0.142489 | 0.288595 | 0.376814 | — | — | — |
| completion_condition.test | LINK | 0.190080 | 0.428232 | 0.508512 | — | — | — |
| completion_condition_select.test | LINK | 0.182275 | 0.423612 | 0.506464 | — | — | — |
| compose.test | RUN | 0.801414 | 4.065248 | 3.983728 | 0.002326 | 0.002260 | 0.001870 |
| compose_select.test | RUN | 0.809175 | 3.962087 | 3.968002 | 0.002332 | 0.001910 | 0.002198 |
| composed.test | RUN | 0.794855 | 3.992715 | 3.793552 | 0.002000 | 0.002009 | 0.001646 |
| composed_select.test | RUN | 0.790698 | 3.925673 | 3.807545 | 0.002010 | 0.001758 | 0.001819 |
| config.test | RUN | 0.409903 | 2.542926 | 1.625211 | 0.001796 | 0.001953 | 0.001771 |
| config_select.test | RUN | 0.469143 | 2.679909 | 1.915937 | 0.001863 | 0.001912 | 0.001758 |
| connect.test | LINK | 1.242959 | 8.441156 | 8.032166 | — | — | — |
| connect_select.test | LINK | 1.269075 | 8.402742 | 8.074619 | — | — | — |
| connect_pipe.test | RUN | 0.708161 | 3.190321 | 3.067383 | 0.001729 | 0.002020 | 0.001884 |
| connect_pipe_select.test | RUN | 0.730113 | 3.320204 | 3.301726 | 0.001705 | 0.002004 | 0.001800 |
| consign.test | RUN | 0.603695 | 3.118815 | 2.880800 | 0.001686 | 0.001753 | 0.001880 |
| consign_select.test | RUN | 0.603091 | 3.179390 | 2.879095 | 0.001835 | 0.001934 | 0.001706 |
| coroutine.test | LINK | 0.148849 | 0.340215 | 0.413389 | — | — | — |
| coroutine_select.test | LINK | 0.151923 | 0.328948 | 0.416457 | — | — | — |
| deadline_timer.test | RUN | 0.867457 | 4.083283 | 4.062288 | 0.003201 | 0.002918 | 0.003173 |
| deadline_timer_select.test | RUN | 0.883216 | 4.011975 | 4.035693 | 0.002807 | 0.003063 | 0.002906 |
| deferred.test | RUN | 0.163072 | 0.312728 | 0.400581 | 0.001361 | 0.001843 | 0.001615 |
| deferred_select.test | RUN | 0.168053 | 0.301932 | 0.400108 | 0.001785 | 0.001865 | 0.001647 |
| detached.test | LINK | 0.184649 | 0.332212 | 0.444169 | — | — | — |
| detached_select.test | LINK | 0.177163 | 0.328550 | 0.442336 | — | — | — |
| disposition.test | RUN | 0.162321 | 0.784424 | 0.802447 | 0.001376 | 0.001868 | 0.001854 |
| disposition_select.test | RUN | 0.162290 | 0.793917 | 0.792075 | 0.001399 | 0.001810 | 0.001778 |
| error.test | RUN | 0.153287 | 0.780085 | 0.709282 | 0.001407 | 0.001760 | 0.001814 |
| error_select.test | RUN | 0.153275 | 0.758214 | 0.711383 | 0.001374 | 0.001847 | 0.001772 |
| file_base.test | LINK | 0.196109 | 0.633282 | 0.792606 | — | — | — |
| file_base_select.test | LINK | 0.195702 | 0.618841 | 0.681553 | — | — | — |
| fwd_first.test | LINK | 0.428574 | 0.968376 | 1.381035 | — | — | — |
| fwd_last.test | LINK | 0.433090 | 0.914146 | 1.397073 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.170077 | 0.377359 | 0.503509 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.165475 | 0.375635 | 0.507146 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.617814 | 3.221282 | 2.694937 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.611215 | 3.344070 | 2.710120 | — | — | — |
| generic_raw_protocol.test | LINK | 0.618430 | 3.222189 | 2.707159 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.606814 | 3.326639 | 2.709640 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.536541 | 2.721648 | 2.330467 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.534238 | 2.753143 | 2.316595 | — | — | — |
| generic_stream_protocol.test | LINK | 0.577461 | 2.936374 | 2.499027 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.573064 | 3.011040 | 2.490948 | — | — | — |
| high_resolution_timer.test | LINK | 0.265237 | 0.556052 | 0.783076 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.275512 | 0.570776 | 0.814100 | — | — | — |
| immediate.test | LINK | 0.190037 | 0.423271 | 0.489983 | — | — | — |
| immediate_select.test | LINK | 0.189714 | 0.429167 | 0.489402 | — | — | — |
| inline_executor.test | RUN | 0.231062 | 0.667744 | 0.724264 | 0.001388 | 0.001362 | 0.001308 |
| inline_executor_select.test | RUN | 0.230593 | 0.656828 | 0.726854 | 0.001390 | 0.001382 | 0.001281 |
| inline_or_executor.test | RUN | 0.360702 | 1.913480 | 1.378956 | 0.001532 | 0.001554 | 0.001303 |
| inline_or_executor_select.test | RUN | 0.369164 | 1.972661 | 1.504222 | 0.001276 | 0.001393 | 0.001285 |
| io_context.test | RUN | 0.507180 | 2.953389 | 2.385691 | 0.002239 | 0.002280 | 0.002174 |
| io_context_select.test | RUN | 0.523121 | 2.886202 | 2.382969 | 0.001827 | 0.002085 | 0.002014 |
| io_context_strand.test | RUN | 0.486773 | 2.500972 | 2.089513 | 0.002222 | 0.002175 | 0.002198 |
| io_context_strand_select.test | RUN | 0.482922 | 2.432411 | 2.125503 | 0.001744 | 0.002036 | 0.002071 |
| ip_address.test | LINK | 0.191178 | 0.578862 | 0.607971 | — | — | — |
| ip_address_select.test | LINK | 0.193810 | 0.584488 | 0.603978 | — | — | — |
| ip_address_v4.test | LINK | 0.196116 | 0.618721 | 0.664642 | — | — | — |
| ip_address_v4_select.test | LINK | 0.192984 | 0.619571 | 0.666373 | — | — | — |
| ip_address_v6.test | LINK | 0.221026 | 0.806177 | 0.829991 | — | — | — |
| ip_address_v6_select.test | LINK | 0.220388 | 0.804958 | 0.821250 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.175259 | 0.400385 | 0.530846 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.175185 | 0.395670 | 0.522125 | — | — | — |
| ip_basic_resolver.test | LINK | 0.271093 | 0.565148 | 1.396588 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.279170 | 0.593903 | 1.416300 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.096885 | 0.195532 | 0.231558 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.100380 | 0.192213 | 0.347078 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.170859 | 0.390792 | 0.888973 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.176424 | 0.393358 | 0.887732 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.163828 | 0.382874 | 0.890804 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.168364 | 0.375576 | 0.891044 | — | — | — |
| ip_host_name.test | RUN | 0.179324 | 0.511411 | 0.953401 | 0.001065 | 0.001352 | 0.001782 |
| ip_host_name_select.test | RUN | 0.173613 | 0.560693 | 0.955464 | 0.001329 | 0.001789 | 0.001758 |
| ip_icmp.test | RUN | 0.752346 | 6.726120 | 5.801045 | 0.001098 | 0.002007 | 0.001749 |
| ip_icmp_select.test | RUN | 0.743929 | 6.861322 | 5.682324 | 0.001359 | 0.002010 | 0.001730 |
| ip_multicast.test | RUN | 0.458270 | 3.431067 | 3.366941 | 0.001456 | 0.001941 | 0.001903 |
| ip_multicast_select.test | RUN | 0.458602 | 3.411850 | 3.320006 | 0.001483 | 0.001829 | 0.001890 |
| ip_resolver_query_base.test | LINK | 0.118524 | 0.319385 | 0.375040 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.118460 | 0.320201 | 0.386659 | — | — | — |
| ip_tcp.test | RUN | 1.073090 | 9.948019 | 8.996274 | 0.001921 | 0.002486 | 0.002668 |
| ip_tcp_select.test | RUN | 1.091578 | 10.309605 | 8.779979 | 0.001767 | 0.002523 | 0.002526 |
| ip_udp.test | RUN | 0.802972 | 7.116155 | 6.172122 | 0.001554 | 0.002074 | 0.001840 |
| ip_udp_select.test | RUN | 0.796025 | 7.237885 | 6.013491 | 0.001604 | 0.002016 | 0.001804 |
| ip_unicast.test | RUN | 0.416705 | 3.103008 | 2.952485 | 0.001395 | 0.001985 | 0.001882 |
| ip_unicast_select.test | RUN | 0.432404 | 3.136684 | 2.934768 | 0.001306 | 0.002016 | 0.001747 |
| ip_v6_only.test | RUN | 0.438295 | 3.170553 | 3.029447 | 0.001526 | 0.002002 | 0.001875 |
| ip_v6_only_select.test | RUN | 0.451269 | 3.294312 | 3.002126 | 0.001349 | 0.002047 | 0.001838 |
| is_read_buffered.test | RUN | 0.313893 | 1.008899 | 1.624025 | 0.001383 | 0.001820 | 0.001406 |
| is_read_buffered_select.test | RUN | 0.324603 | 1.042185 | 1.666921 | 0.001294 | 0.001850 | 0.001498 |
| is_write_buffered.test | RUN | 0.323157 | 0.998183 | 1.700430 | 0.001390 | 0.001755 | 0.001648 |
| is_write_buffered_select.test | RUN | 0.319441 | 1.058948 | 1.679574 | 0.001286 | 0.001852 | 0.001600 |
| local_basic_endpoint.test | LINK | 0.170954 | 0.562459 | 0.868538 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.171465 | 0.551695 | 0.871067 | — | — | — |
| local_connect_pair.test | LINK | 0.412870 | 3.122953 | 2.787063 | — | — | — |
| local_connect_pair_select.test | LINK | 0.422424 | 3.147665 | 2.818081 | — | — | — |
| local_datagram_protocol.test | LINK | 0.517892 | 4.100700 | 3.922824 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.541000 | 4.150843 | 3.788190 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.814288 | 3.984400 | 3.828248 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.819485 | 4.042843 | 3.820252 | — | — | — |
| local_stream_protocol.test | LINK | 0.757154 | 3.785525 | 3.625627 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.775295 | 3.819630 | 3.609797 | — | — | — |
| placeholders.test | LINK | 0.157701 | 0.315971 | 0.423454 | — | — | — |
| placeholders_select.test | LINK | 0.152079 | 0.314084 | 0.408077 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.418834 | 0.833212 | 1.210279 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.424958 | 0.893955 | 1.510011 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.427231 | 0.853806 | 1.231379 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.428817 | 0.874163 | 1.475143 | — | — | — |
| posix_descriptor_base.test | LINK | 0.181180 | 0.324213 | 0.427545 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.177370 | 0.334747 | 0.384107 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.791355 | 3.826139 | 3.545299 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.804337 | 3.895973 | 3.668888 | — | — | — |
| prepend.test | RUN | 0.626806 | 3.136162 | 2.878093 | 0.001906 | 0.001907 | 0.001706 |
| prepend_select.test | RUN | 0.633276 | 3.218275 | 2.859578 | 0.001641 | 0.001840 | 0.001566 |
| random_access_file.test | LINK | 0.380902 | 0.751318 | 0.969129 | — | — | — |
| random_access_file_select.test | LINK | 0.402143 | 0.809826 | 1.249295 | — | — | — |
| read.test | RUN | 1.845871 | 19.179798 | 16.475933 | 0.002512 | 0.002541 | 0.002470 |
| read_select.test | RUN | 1.875494 | 18.940328 | 16.495271 | 0.002245 | 0.002398 | 0.002419 |
| read_at.test | RUN | 1.833584 | 27.210767 | 22.256039 | 0.003126 | 0.002914 | 0.002586 |
| read_at_select.test | RUN | 1.868990 | 26.775388 | 22.570361 | 0.002898 | 0.002972 | 0.002676 |
| read_until.test | RUN | 0.971386 | 7.394908 | 5.887318 | 0.002072 | 0.002038 | 0.002002 |
| read_until_select.test | RUN | 0.984713 | 7.412465 | 6.098949 | 0.001822 | 0.001838 | 0.001766 |
| readable_pipe.test | LINK | 0.629348 | 3.106494 | 2.783731 | — | — | — |
| readable_pipe_select.test | LINK | 0.648126 | 3.276749 | 3.081939 | — | — | — |
| recycling_allocator.test | RUN | 0.207919 | 0.493162 | 0.626450 | 0.001742 | 0.001751 | 0.001692 |
| recycling_allocator_select.test | RUN | 0.203482 | 0.485178 | 0.615988 | 0.001583 | 0.001457 | 0.001694 |
| redirect_disposition.test | LINK | 0.811754 | 4.421875 | 4.372928 | — | — | — |
| redirect_disposition_select.test | LINK | 0.821350 | 4.405123 | 4.304145 | — | — | — |
| redirect_error.test | LINK | 0.734400 | 3.688946 | 3.794485 | — | — | — |
| redirect_error_select.test | LINK | 0.751089 | 3.628994 | 3.765619 | — | — | — |
| registered_buffer.test | LINK | 0.204887 | 0.395709 | 0.571574 | — | — | — |
| registered_buffer_select.test | LINK | 0.206244 | 0.396738 | 0.523655 | — | — | — |
| signal_set.test | RUN | 0.596781 | 3.085694 | 2.621406 | 0.001624 | 0.001774 | 0.001741 |
| signal_set_select.test | RUN | 0.625497 | 3.195647 | 2.914382 | 0.001776 | 0.001774 | 0.001740 |
| signal_set_base.test | LINK | 0.172265 | 0.324113 | 0.412689 | — | — | — |
| signal_set_base_select.test | LINK | 0.173954 | 0.326919 | 0.416641 | — | — | — |
| socket_base.test | RUN | 0.747463 | 4.647850 | 4.095626 | 0.002020 | 0.002116 | 0.001792 |
| socket_base_select.test | RUN | 0.752981 | 4.531614 | 4.054845 | 0.001978 | 0.001872 | 0.001902 |
| spawn.test | RUN | 1.268947 | 7.434574 | 6.861548 | 0.002112 | 0.002076 | 0.002102 |
| spawn_select.test | RUN | 1.276171 | 7.442833 | 6.872996 | 0.002044 | 0.002138 | 0.002046 |
| static_thread_pool.test | RUN | 0.355916 | 0.764211 | 0.989453 | 0.001638 | 0.001731 | 0.001756 |
| static_thread_pool_select.test | RUN | 0.369772 | 0.802839 | 1.242260 | 0.001644 | 0.001572 | 0.001688 |
| steady_timer.test | LINK | 0.391761 | 0.829820 | 1.368824 | — | — | — |
| steady_timer_select.test | LINK | 0.411779 | 0.885278 | 1.339977 | — | — | — |
| strand.test | RUN | 0.811124 | 4.169126 | 4.122736 | 0.002593 | 0.002831 | 0.002583 |
| strand_select.test | RUN | 0.795927 | 4.146094 | 4.172537 | 0.002115 | 0.002578 | 0.002665 |
| stream_file.test | LINK | 0.392022 | 0.768395 | 1.014579 | — | — | — |
| stream_file_select.test | LINK | 0.399708 | 0.790885 | 1.278139 | — | — | — |
| streambuf.test | RUN | 0.213373 | 0.425274 | 0.739081 | 0.001345 | 0.001365 | 0.001848 |
| streambuf_select.test | RUN | 0.188445 | 0.424776 | 0.678188 | 0.001334 | 0.001339 | 0.001576 |
| system_timer.test | LINK | 0.510753 | 2.734003 | 2.700450 | — | — | — |
| system_timer_select.test | LINK | 0.507066 | 2.682405 | 2.376541 | — | — | — |
| system_context.test | LINK | 0.244510 | 0.495629 | 0.585692 | — | — | — |
| system_context_select.test | LINK | 0.251228 | 0.527719 | 0.735440 | — | — | — |
| system_executor.test | LINK | 0.311720 | 1.559733 | 1.112735 | — | — | — |
| system_executor_select.test | LINK | 0.322241 | 1.521055 | 1.281462 | — | — | — |
| this_coro.test | LINK | 0.102526 | 0.191296 | 0.243686 | — | — | — |
| this_coro_select.test | LINK | 0.099046 | 0.189935 | 0.248163 | — | — | — |
| thread_pool.test | RUN | 0.365456 | 2.067299 | 1.562946 | 0.002588 | 0.003268 | 0.002776 |
| thread_pool_select.test | RUN | 0.375090 | 2.077258 | 1.657412 | 0.002578 | 0.002884 | 0.002810 |
| time_traits.test | LINK | 0.214653 | 0.597162 | 0.498070 | — | — | — |
| time_traits_select.test | LINK | 0.225883 | 0.592665 | 0.479693 | — | — | — |
| ts_buffer.test | LINK | 0.205449 | 0.635142 | 0.505221 | — | — | — |
| ts_buffer_select.test | LINK | 0.212513 | 0.654901 | 0.691482 | — | — | — |
| ts_executor.test | LINK | 0.280879 | 0.903383 | 1.248753 | — | — | — |
| ts_executor_select.test | LINK | 0.300956 | 0.949691 | 1.188342 | — | — | — |
| ts_internet.test | LINK | 0.306783 | 0.985992 | 1.615032 | — | — | — |
| ts_internet_select.test | LINK | 0.322239 | 1.013482 | 1.658128 | — | — | — |
| ts_io_context.test | LINK | 0.249479 | 0.758985 | 0.977936 | — | — | — |
| ts_io_context_select.test | LINK | 0.267870 | 0.789227 | 1.261303 | — | — | — |
| ts_net.test | LINK | 0.366165 | 1.178415 | 1.988201 | — | — | — |
| ts_net_select.test | LINK | 0.379671 | 1.210474 | 2.044915 | — | — | — |
| ts_netfwd.test | LINK | 0.366421 | 1.190256 | 2.013159 | — | — | — |
| ts_netfwd_select.test | LINK | 0.383186 | 1.216656 | 2.018395 | — | — | — |
| ts_socket.test | LINK | 0.308430 | 0.927753 | 1.531622 | — | — | — |
| ts_socket_select.test | LINK | 0.318748 | 0.953158 | 1.580752 | — | — | — |
| ts_timer.test | LINK | 0.275994 | 0.839006 | 1.317251 | — | — | — |
| ts_timer_select.test | LINK | 0.276810 | 0.868934 | 1.370863 | — | — | — |
| use_awaitable.test | LINK | 0.097764 | 0.284688 | 0.341901 | — | — | — |
| use_awaitable_select.test | LINK | 0.097186 | 0.293517 | 0.385681 | — | — | — |
| wait_traits.test | LINK | 0.096782 | 0.283725 | 0.368948 | — | — | — |
| wait_traits_select.test | LINK | 0.098583 | 0.287000 | 0.364395 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.099556 | 0.286708 | 0.385608 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.098568 | 0.287183 | 0.344577 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.101339 | 0.273284 | 0.358204 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.096974 | 0.276482 | 0.361867 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.099993 | 0.278074 | 0.361749 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.097965 | 0.275668 | 0.360903 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.100195 | 0.279658 | 0.366221 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.097759 | 0.276458 | 0.362558 | — | — | — |
| windows_object_handle.test | LINK | 0.260438 | 0.750182 | 0.993876 | — | — | — |
| windows_object_handle_select.test | LINK | 0.365887 | 0.810449 | 1.274973 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.397972 | 0.824139 | 1.118158 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.416779 | 0.863895 | 1.359065 | — | — | — |
| windows_random_access_handle.test | LINK | 0.369028 | 0.758287 | 1.017486 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.388911 | 0.809040 | 1.236572 | — | — | — |
| windows_stream_handle.test | LINK | 0.372327 | 0.757229 | 1.023154 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.391545 | 0.816774 | 1.282874 | — | — | — |
| writable_pipe.test | LINK | 0.653278 | 3.121589 | 3.005199 | — | — | — |
| writable_pipe_select.test | LINK | 0.669500 | 3.289396 | 3.218487 | — | — | — |
| write.test | RUN | 1.826611 | 16.040970 | 16.547025 | 0.002458 | 0.002411 | 0.002345 |
| write_select.test | RUN | 1.841347 | 16.312794 | 16.635895 | 0.002496 | 0.002480 | 0.002508 |
| write_at.test | RUN | 1.880833 | 22.452629 | 20.867027 | 0.002794 | 0.002395 | 0.002684 |
| write_at_select.test | RUN | 1.893110 | 22.211823 | 21.160209 | 0.002797 | 0.002640 | 0.002558 |
| any_executor.test | RUN | 0.805923 | 7.370299 | 6.279816 | 0.002481 | 0.002330 | 0.002327 |
| blocking.test | RUN | 1.963890 | 9.345568 | 13.495470 | 0.007259 | 0.006703 | 0.007416 |
| blocking_adaptation.test | RUN | 0.959922 | 4.115461 | 6.249274 | 0.004364 | 0.004214 | 0.004141 |
| context_as.test | RUN | 0.535197 | 2.793263 | 2.102582 | 0.001894 | 0.001978 | 0.001884 |
| executor.test | RUN | 0.157469 | 0.278679 | 0.392684 | 0.001815 | 0.001708 | 0.001628 |
| inline_exception_handling.test | RUN | 2.012587 | 8.902281 | 13.772874 | 0.005130 | 0.004989 | 0.005027 |
| invocable_archetype.test | RUN | 0.147026 | 0.291219 | 0.382776 | 0.001794 | 0.001802 | 0.001674 |
| mapping.test | RUN | 1.775959 | 8.707702 | 12.999431 | 0.005170 | 0.005153 | 0.005153 |
| outstanding_work.test | RUN | 0.890960 | 3.806246 | 6.042477 | 0.004207 | 0.003588 | 0.004098 |
| prefer_only.test | RUN | 0.284939 | 1.515874 | 1.372731 | 0.001814 | 0.001782 | 0.001778 |
| relationship.test | RUN | 0.829818 | 3.714975 | 5.965255 | 0.002806 | 0.003989 | 0.003952 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.000×, 1.003× | 1.011× |
| clang | 0.998× | 0.996×, 1.001× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001589s | 0.001587s | 0.001574s | byte equality observed |
| any_completion_executor_select.test | 5 | 0.001552s | 0.001586s | 0.001567s | byte equality observed |
| any_completion_handler.test | 10 | 0.001256s | 0.001248s | 0.001231s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001248s | 0.001241s | 0.001205s | byte equality observed |
| any_io_executor.test | 6 | 0.001557s | 0.001576s | 0.001562s | byte equality observed |
| any_io_executor_select.test | 3 | 0.001524s | 0.001549s | 0.001543s | byte equality observed |
| append.test | 10 | 0.001195s | 0.001187s | 0.001145s | byte equality observed |
| append_select.test | 10 | 0.001152s | 0.001162s | 0.001139s | byte equality observed |
| as_tuple.test | 8 | 0.001271s | 0.001260s | 0.001258s | byte equality observed |
| as_tuple_select.test | 10 | 0.001186s | 0.001200s | 0.001192s | byte equality observed |
| bind_allocator.test | 1 | 0.001634s | 0.001659s | 0.001594s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001394s | 0.001388s | 0.001360s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001150s | 0.001145s | 0.001150s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001042s | 0.001034s | 0.001025s | byte equality observed |
| bind_executor.test | 1 | 0.001667s | 0.001649s | 0.001646s | byte equality observed |
| bind_executor_select.test | 1 | 0.001972s | 0.001961s | 0.001937s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001090s | 0.001082s | 0.001066s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001090s | 0.001109s | 0.001058s | byte equality observed |
| buffer.test | 10 | 0.001037s | 0.001029s | 0.001034s | byte equality observed |
| buffer_select.test | 10 | 0.001048s | 0.001019s | 0.001025s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001349s | 0.001358s | 0.001356s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001300s | 0.001313s | 0.001305s | byte equality observed |
| buffered_stream.test | 10 | 0.001326s | 0.001307s | 0.001327s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001306s | 0.001303s | 0.001319s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001316s | 0.001317s | 0.001312s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001291s | 0.001330s | 0.001301s | byte equality observed |
| buffers_iterator.test | 10 | 0.000995s | 0.000999s | 0.001025s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000972s | 0.000988s | 0.000979s | byte equality observed |
| cancel_after.test | 1 | 0.003191s | 0.003177s | 0.003353s | byte equality observed |
| cancel_after_select.test | 1 | 0.002757s | 0.002664s | 0.002789s | byte equality observed |
| cancel_at.test | 1 | 0.003518s | 0.003409s | 0.003479s | byte equality observed |
| cancel_at_select.test | 1 | 0.003432s | 0.003246s | 0.003318s | byte equality observed |
| co_composed.test | 10 | 0.001034s | 0.001008s | 0.001062s | byte equality observed |
| co_composed_select.test | 10 | 0.000976s | 0.000991s | 0.001009s | byte equality observed |
| compose.test | 1 | 0.001705s | 0.001555s | 0.001777s | byte equality observed |
| compose_select.test | 1 | 0.001386s | 0.001423s | 0.001406s | byte equality observed |
| composed.test | 1 | 0.002005s | 0.002064s | 0.002030s | byte equality observed |
| composed_select.test | 1 | 0.001465s | 0.001655s | 0.001494s | byte equality observed |
| config.test | 10 | 0.001074s | 0.001088s | 0.001100s | byte equality observed |
| config_select.test | 10 | 0.001061s | 0.001077s | 0.001074s | byte equality observed |
| connect_pipe.test | 10 | 0.001114s | 0.001109s | 0.001111s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001092s | 0.001088s | 0.001091s | byte equality observed |
| consign.test | 10 | 0.001091s | 0.001072s | 0.001074s | byte equality observed |
| consign_select.test | 10 | 0.001035s | 0.001082s | 0.001026s | byte equality observed |
| deadline_timer.test | 1 | 0.002315s | 0.002401s | 0.002335s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002098s | 0.002163s | 0.002155s | byte equality observed |
| deferred.test | 10 | 0.000995s | 0.000984s | 0.001002s | byte equality observed |
| deferred_select.test | 10 | 0.000946s | 0.000939s | 0.000956s | byte equality observed |
| disposition.test | 10 | 0.000998s | 0.000995s | 0.000999s | byte equality observed |
| disposition_select.test | 10 | 0.000996s | 0.000992s | 0.000999s | byte equality observed |
| error.test | 10 | 0.000977s | 0.000968s | 0.000974s | byte equality observed |
| error_select.test | 10 | 0.000970s | 0.000973s | 0.000970s | byte equality observed |
| inline_executor.test | 10 | 0.000982s | 0.000978s | 0.000985s | byte equality observed |
| inline_executor_select.test | 10 | 0.000977s | 0.000960s | 0.000982s | byte equality observed |
| inline_or_executor.test | 10 | 0.000987s | 0.000984s | 0.000977s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000987s | 0.000992s | 0.000978s | byte equality observed |
| io_context.test | 1 | 0.001910s | 0.001832s | 0.001913s | byte equality observed |
| io_context_select.test | 1 | 0.002241s | 0.002168s | 0.002256s | byte equality observed |
| io_context_strand.test | 1 | 0.002261s | 0.002228s | 0.002239s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002015s | 0.001973s | 0.002066s | byte equality observed |
| ip_host_name.test | 10 | 0.000999s | 0.000991s | 0.001000s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000955s | 0.000947s | 0.000958s | byte equality observed |
| ip_icmp.test | 10 | 0.000993s | 0.000994s | 0.000977s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000985s | 0.000994s | 0.000971s | byte equality observed |
| ip_multicast.test | 10 | 0.001065s | 0.001064s | 0.001060s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001050s | 0.001040s | 0.001038s | byte equality observed |
| ip_tcp.test | 10 | 0.001458s | 0.001443s | 0.001453s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001397s | 0.001384s | 0.001386s | byte equality observed |
| ip_udp.test | 10 | 0.001076s | 0.001070s | 0.001075s | byte equality observed |
| ip_udp_select.test | 10 | 0.001069s | 0.001054s | 0.001054s | byte equality observed |
| ip_unicast.test | 10 | 0.001028s | 0.001031s | 0.001020s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001007s | 0.001014s | 0.001006s | byte equality observed |
| ip_v6_only.test | 10 | 0.001033s | 0.001037s | 0.001051s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001021s | 0.001015s | 0.001028s | byte equality observed |
| is_read_buffered.test | 10 | 0.000955s | 0.000935s | 0.000979s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000942s | 0.000975s | 0.000973s | byte equality observed |
| is_write_buffered.test | 10 | 0.000956s | 0.000996s | 0.000990s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000959s | 0.000971s | 0.000992s | byte equality observed |
| prepend.test | 10 | 0.001042s | 0.001092s | 0.001050s | byte equality observed |
| prepend_select.test | 10 | 0.001031s | 0.001073s | 0.001033s | byte equality observed |
| read.test | 10 | 0.001444s | 0.001424s | 0.001421s | byte equality observed |
| read_at.test | 10 | 0.001849s | 0.001862s | 0.001657s | byte equality observed |
| read_at_select.test | 10 | 0.001835s | 0.001792s | 0.001667s | byte equality observed |
| read_select.test | 10 | 0.001454s | 0.001424s | 0.001436s | byte equality observed |
| read_until.test | 10 | 0.001188s | 0.001158s | 0.001188s | byte equality observed |
| read_until_select.test | 10 | 0.001217s | 0.001237s | 0.001170s | byte equality observed |
| recycling_allocator.test | 10 | 0.000996s | 0.000981s | 0.001018s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001002s | 0.001038s | 0.001016s | byte equality observed |
| signal_set.test | 10 | 0.001038s | 0.001029s | 0.001016s | byte equality observed |
| signal_set_select.test | 10 | 0.001049s | 0.001021s | 0.001039s | byte equality observed |
| socket_base.test | 10 | 0.001137s | 0.001155s | 0.001134s | byte equality observed |
| socket_base_select.test | 10 | 0.001098s | 0.001147s | 0.001144s | byte equality observed |
| spawn.test | 10 | 0.001216s | 0.001190s | 0.001239s | byte equality observed |
| spawn_select.test | 10 | 0.001222s | 0.001213s | 0.001214s | byte equality observed |
| static_thread_pool.test | 10 | 0.000980s | 0.000991s | 0.001001s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000987s | 0.000977s | 0.000969s | byte equality observed |
| strand.test | 1 | 0.001914s | 0.001911s | 0.001975s | byte equality observed |
| strand_select.test | 1 | 0.001596s | 0.001603s | 0.001640s | byte equality observed |
| streambuf.test | 10 | 0.001053s | 0.001057s | 0.001046s | byte equality observed |
| streambuf_select.test | 10 | 0.001008s | 0.001054s | 0.001030s | byte equality observed |
| thread_pool.test | 10 | 0.002285s | 0.002315s | 0.002352s | byte equality observed |
| thread_pool_select.test | 10 | 0.002242s | 0.002257s | 0.002340s | byte equality observed |
| write.test | 10 | 0.001519s | 0.001488s | 0.001519s | byte equality observed |
| write_at.test | 10 | 0.001608s | 0.001597s | 0.001621s | byte equality observed |
| write_at_select.test | 10 | 0.001589s | 0.001547s | 0.001569s | byte equality observed |
| write_select.test | 10 | 0.001502s | 0.001469s | 0.001505s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
