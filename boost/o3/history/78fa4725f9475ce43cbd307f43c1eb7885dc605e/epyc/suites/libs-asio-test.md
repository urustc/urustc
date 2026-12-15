# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.864405 | 5.153168 | 5.273264 | 0.003000 | 0.003046 | 0.002958 |
| any_completion_executor_select.test | RUN | 0.857835 | 5.139316 | 5.581445 | 0.002743 | 0.002874 | 0.002903 |
| any_completion_handler.test | RUN | 0.988405 | 4.493942 | 4.778127 | 0.002080 | 0.002507 | 0.002079 |
| any_completion_handler_select.test | RUN | 0.977028 | 4.641485 | 5.189288 | 0.002247 | 0.002534 | 0.002346 |
| any_io_executor.test | RUN | 0.896481 | 5.450673 | 5.662115 | 0.002531 | 0.002732 | 0.002774 |
| any_io_executor_select.test | RUN | 0.924154 | 5.344869 | 5.935439 | 0.002605 | 0.002864 | 0.002810 |
| append.test | RUN | 0.820662 | 4.185282 | 4.401049 | 0.001981 | 0.002288 | 0.002152 |
| append_select.test | RUN | 0.845206 | 4.293395 | 4.244542 | 0.002009 | 0.002150 | 0.002006 |
| as_tuple.test | RUN | 1.016429 | 5.109002 | 5.835116 | 0.002018 | 0.002235 | 0.002293 |
| as_tuple_select.test | RUN | 1.064927 | 5.065911 | 5.918381 | 0.002148 | 0.002250 | 0.002310 |
| associated_allocator.test | LINK | 0.242318 | 0.480598 | 0.740237 | — | — | — |
| associated_allocator_select.test | LINK | 0.240371 | 0.490568 | 0.739181 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.263316 | 0.523390 | 0.804662 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.266881 | 0.523001 | 0.803684 | — | — | — |
| associated_executor.test | LINK | 0.372233 | 0.903780 | 1.278766 | — | — | — |
| associated_executor_select.test | LINK | 0.373758 | 0.863938 | 1.243940 | — | — | — |
| associated_immediate_executor.test | LINK | 0.341755 | 0.821347 | 1.080732 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.345816 | 0.785354 | 1.103351 | — | — | — |
| associator.test | LINK | 0.186845 | 0.402502 | 0.612720 | — | — | — |
| associator_select.test | LINK | 0.192500 | 0.389980 | 0.569589 | — | — | — |
| awaitable.test | LINK | 0.191976 | 0.389921 | 0.571265 | — | — | — |
| awaitable_select.test | LINK | 0.188436 | 0.383784 | 0.541728 | — | — | — |
| basic_datagram_socket.test | LINK | 0.566634 | 1.215736 | 2.319010 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.586678 | 1.246882 | 2.349842 | — | — | — |
| basic_deadline_timer.test | LINK | 0.690485 | 1.423174 | 2.657513 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.707110 | 1.463761 | 2.716776 | — | — | — |
| basic_file.test | LINK | 0.193198 | 0.392395 | 0.533551 | — | — | — |
| basic_file_select.test | LINK | 0.190823 | 0.399417 | 0.560604 | — | — | — |
| basic_random_access_file.test | LINK | 0.192179 | 0.388357 | 0.554822 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.192290 | 0.395168 | 0.584068 | — | — | — |
| basic_raw_socket.test | LINK | 0.577789 | 1.218609 | 2.292292 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.585475 | 1.250986 | 2.389376 | — | — | — |
| basic_readable_pipe.test | LINK | 0.567767 | 1.157356 | 1.957771 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.587191 | 1.238056 | 2.510491 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.571746 | 1.213101 | 2.331737 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.577438 | 1.248229 | 2.353686 | — | — | — |
| basic_signal_set.test | LINK | 0.534387 | 1.115594 | 1.767362 | — | — | — |
| basic_signal_set_select.test | LINK | 0.557827 | 1.211515 | 2.217454 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.568797 | 1.225345 | 2.209741 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.582816 | 1.266207 | 2.320912 | — | — | — |
| basic_stream_file.test | LINK | 0.199276 | 0.375579 | 0.606493 | — | — | — |
| basic_stream_file_select.test | LINK | 0.190870 | 0.384897 | 0.613247 | — | — | — |
| basic_stream_socket.test | LINK | 0.571432 | 1.233130 | 2.291699 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.594342 | 1.304536 | 2.346307 | — | — | — |
| basic_streambuf.test | LINK | 0.284692 | 0.569373 | 0.892232 | — | — | — |
| basic_streambuf_select.test | LINK | 0.293182 | 0.588196 | 0.920640 | — | — | — |
| basic_waitable_timer.test | LINK | 0.545009 | 1.138484 | 2.137720 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.556686 | 1.165723 | 2.241304 | — | — | — |
| basic_writable_pipe.test | LINK | 0.552550 | 1.175512 | 1.897314 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.588255 | 1.277615 | 2.497395 | — | — | — |
| bind_allocator.test | RUN | 0.877526 | 4.279106 | 4.781510 | 0.002539 | 0.002022 | 0.002626 |
| bind_allocator_select.test | RUN | 0.902704 | 4.344516 | 4.838748 | 0.001904 | 0.002429 | 0.002300 |
| bind_cancellation_slot.test | RUN | 0.902031 | 4.415312 | 4.730386 | 0.001660 | 0.001599 | 0.001667 |
| bind_cancellation_slot_select.test | RUN | 0.898303 | 4.367480 | 4.489351 | 0.001588 | 0.001732 | 0.001591 |
| bind_executor.test | RUN | 0.548567 | 2.897216 | 2.890156 | 0.002155 | 0.002763 | 0.002842 |
| bind_executor_select.test | RUN | 0.569391 | 3.074438 | 2.892574 | 0.002183 | 0.002887 | 0.002134 |
| bind_immediate_executor.test | RUN | 0.421679 | 2.558719 | 2.166171 | 0.001491 | 0.001550 | 0.001599 |
| bind_immediate_executor_select.test | RUN | 0.435547 | 2.422268 | 2.305434 | 0.001623 | 0.001606 | 0.001585 |
| buffer.test | RUN | 0.261546 | 1.027966 | 1.143026 | 0.001524 | 0.001504 | 0.001493 |
| buffer_select.test | RUN | 0.261670 | 1.018882 | 1.160295 | 0.001587 | 0.001468 | 0.001522 |
| buffer_registration.test | LINK | 0.218307 | 0.518217 | 0.682171 | — | — | — |
| buffer_registration_select.test | LINK | 0.218726 | 0.516741 | 0.683620 | — | — | — |
| buffered_read_stream.test | RUN | 0.902937 | 6.995066 | 7.227198 | 0.002000 | 0.002502 | 0.002842 |
| buffered_read_stream_select.test | RUN | 0.912038 | 6.925615 | 7.661898 | 0.001902 | 0.002346 | 0.002669 |
| buffered_stream.test | RUN | 1.597117 | 10.294738 | 11.142658 | 0.002542 | 0.002740 | 0.002682 |
| buffered_stream_select.test | RUN | 1.759045 | 10.366974 | 10.995095 | 0.002635 | 0.002755 | 0.002832 |
| buffered_write_stream.test | RUN | 1.613403 | 8.849632 | 9.434629 | 0.002472 | 0.002842 | 0.002712 |
| buffered_write_stream_select.test | RUN | 1.638010 | 8.925844 | 9.184097 | 0.002601 | 0.002581 | 0.003069 |
| buffers_iterator.test | RUN | 0.343550 | 0.885295 | 1.636183 | 0.001980 | 0.002151 | 0.002054 |
| buffers_iterator_select.test | RUN | 0.355982 | 0.896594 | 1.649454 | 0.002101 | 0.002004 | 0.002292 |
| cancel_after.test | RUN | 1.320021 | 6.961184 | 7.239566 | 0.003817 | 0.004510 | 0.004582 |
| cancel_after_select.test | RUN | 1.330596 | 6.931128 | 7.212780 | 0.004022 | 0.004101 | 0.003994 |
| cancel_at.test | RUN | 1.299677 | 5.770533 | 6.312782 | 0.003181 | 0.003912 | 0.003831 |
| cancel_at_select.test | RUN | 1.225974 | 5.662199 | 6.093496 | 0.003377 | 0.003706 | 0.003811 |
| cancellation_signal.test | LINK | 0.168210 | 0.304238 | 0.429544 | — | — | — |
| cancellation_signal_select.test | LINK | 0.191050 | 0.312502 | 0.441365 | — | — | — |
| cancellation_state.test | LINK | 0.188870 | 0.307406 | 0.431645 | — | — | — |
| cancellation_state_select.test | LINK | 0.247309 | 0.313323 | 0.434692 | — | — | — |
| cancellation_type.test | LINK | 0.186007 | 0.243012 | 0.346334 | — | — | — |
| cancellation_type_select.test | LINK | 0.193025 | 0.247464 | 0.342120 | — | — | — |
| co_composed.test | RUN | 0.189409 | 0.248865 | 0.382511 | 0.001772 | 0.001442 | 0.002272 |
| co_composed_select.test | RUN | 0.192701 | 0.248652 | 0.384768 | 0.001444 | 0.001484 | 0.002022 |
| co_spawn.test | LINK | 0.196496 | 0.250010 | 0.472744 | — | — | — |
| co_spawn_select.test | LINK | 0.194224 | 0.253643 | 0.556848 | — | — | — |
| completion_condition.test | LINK | 0.249690 | 0.431999 | 0.793046 | — | — | — |
| completion_condition_select.test | LINK | 0.245124 | 0.567130 | 0.770583 | — | — | — |
| compose.test | RUN | 1.059488 | 5.338966 | 5.941596 | 0.002332 | 0.002072 | 0.002726 |
| compose_select.test | RUN | 1.080780 | 5.274523 | 5.791487 | 0.002398 | 0.002534 | 0.002011 |
| composed.test | RUN | 1.069423 | 5.370236 | 5.816357 | 0.002112 | 0.002172 | 0.002125 |
| composed_select.test | RUN | 0.996294 | 5.151068 | 5.741771 | 0.001980 | 0.002092 | 0.002090 |
| config.test | RUN | 0.532284 | 3.362013 | 2.418761 | 0.002142 | 0.002278 | 0.002286 |
| config_select.test | RUN | 0.601766 | 3.665613 | 3.198000 | 0.002216 | 0.002050 | 0.002448 |
| connect.test | LINK | 1.637992 | 11.218199 | 12.171979 | — | — | — |
| connect_select.test | LINK | 1.667510 | 11.197248 | 11.977220 | — | — | — |
| connect_pipe.test | RUN | 0.922112 | 4.314277 | 4.640212 | 0.002063 | 0.002223 | 0.002156 |
| connect_pipe_select.test | RUN | 0.973876 | 4.530988 | 5.077708 | 0.002096 | 0.002386 | 0.002329 |
| consign.test | RUN | 0.810004 | 4.240729 | 4.393148 | 0.002052 | 0.002096 | 0.002178 |
| consign_select.test | RUN | 0.812571 | 4.398091 | 4.365386 | 0.001852 | 0.002090 | 0.002292 |
| coroutine.test | LINK | 0.205143 | 0.460011 | 0.673936 | — | — | — |
| coroutine_select.test | LINK | 0.208457 | 0.462880 | 0.633044 | — | — | — |
| deadline_timer.test | RUN | 1.188182 | 5.519192 | 6.018267 | 0.003504 | 0.003802 | 0.003908 |
| deadline_timer_select.test | RUN | 1.177091 | 5.465325 | 5.945496 | 0.002826 | 0.003675 | 0.003684 |
| deferred.test | RUN | 0.211086 | 0.415505 | 0.649916 | 0.002014 | 0.002158 | 0.002142 |
| deferred_select.test | RUN | 0.206913 | 0.436573 | 0.671738 | 0.001677 | 0.002040 | 0.002171 |
| detached.test | LINK | 0.227250 | 0.480361 | 0.720836 | — | — | — |
| detached_select.test | LINK | 0.228334 | 0.482891 | 0.726383 | — | — | — |
| disposition.test | RUN | 0.202253 | 1.098416 | 1.262199 | 0.001528 | 0.002284 | 0.002249 |
| disposition_select.test | RUN | 0.202723 | 1.087893 | 1.274649 | 0.001504 | 0.002310 | 0.002216 |
| error.test | RUN | 0.181109 | 1.055436 | 1.113852 | 0.001506 | 0.002252 | 0.002064 |
| error_select.test | RUN | 0.181024 | 1.056883 | 1.098162 | 0.001548 | 0.002185 | 0.002032 |
| file_base.test | LINK | 0.230114 | 0.872190 | 1.000924 | — | — | — |
| file_base_select.test | LINK | 0.227843 | 0.756700 | 0.892762 | — | — | — |
| fwd_first.test | LINK | 0.523164 | 1.263687 | 2.098876 | — | — | — |
| fwd_last.test | LINK | 0.519062 | 1.188034 | 2.039621 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.198334 | 0.489422 | 0.762981 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.196268 | 0.483348 | 0.760316 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.775285 | 4.135711 | 3.941597 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.755092 | 4.226154 | 3.836518 | — | — | — |
| generic_raw_protocol.test | LINK | 0.769419 | 4.099100 | 3.906228 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.750688 | 4.220999 | 3.927773 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.671463 | 3.471547 | 3.363070 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.664036 | 3.516513 | 3.353653 | — | — | — |
| generic_stream_protocol.test | LINK | 0.710878 | 3.785818 | 3.677737 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.703508 | 3.840024 | 3.678033 | — | — | — |
| high_resolution_timer.test | LINK | 0.325450 | 0.733840 | 1.203458 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.329679 | 0.750627 | 1.217969 | — | — | — |
| immediate.test | LINK | 0.255706 | 0.553494 | 0.712917 | — | — | — |
| immediate_select.test | LINK | 0.233206 | 0.557836 | 0.726746 | — | — | — |
| inline_executor.test | RUN | 0.282226 | 0.854596 | 1.080603 | 0.001478 | 0.001556 | 0.001616 |
| inline_executor_select.test | RUN | 0.280511 | 0.849016 | 1.079460 | 0.001426 | 0.001528 | 0.002252 |
| inline_or_executor.test | RUN | 0.446022 | 2.452791 | 2.028724 | 0.001568 | 0.001640 | 0.001590 |
| inline_or_executor_select.test | RUN | 0.459897 | 2.504350 | 2.221407 | 0.001451 | 0.001618 | 0.001496 |
| io_context.test | RUN | 0.624880 | 3.765531 | 3.464835 | 0.002599 | 0.002634 | 0.002608 |
| io_context_select.test | RUN | 0.631830 | 3.662565 | 3.456916 | 0.002404 | 0.002314 | 0.002514 |
| io_context_strand.test | RUN | 0.599369 | 4.155412 | 3.637864 | 0.002599 | 0.002960 | 0.002546 |
| io_context_strand_select.test | RUN | 0.613140 | 4.335826 | 3.639065 | 0.002330 | 0.002470 | 0.002488 |
| ip_address.test | LINK | 0.233475 | 1.187216 | 1.651770 | — | — | — |
| ip_address_select.test | LINK | 0.234613 | 1.177839 | 1.579451 | — | — | — |
| ip_address_v4.test | LINK | 0.238181 | 1.274178 | 1.015608 | — | — | — |
| ip_address_v4_select.test | LINK | 0.235873 | 1.273534 | 1.009758 | — | — | — |
| ip_address_v6.test | LINK | 0.270718 | 1.398184 | 1.245185 | — | — | — |
| ip_address_v6_select.test | LINK | 0.269330 | 1.172459 | 1.235713 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.212007 | 0.523622 | 0.822191 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.209131 | 0.517579 | 0.810614 | — | — | — |
| ip_basic_resolver.test | LINK | 0.334545 | 0.738127 | 1.173406 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.342728 | 0.766377 | 1.242877 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.116920 | 0.247378 | 0.343801 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.119477 | 0.249753 | 0.350131 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.205203 | 0.502985 | 0.783796 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.207115 | 0.501812 | 0.787957 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.202719 | 0.478903 | 0.758281 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.201888 | 0.482615 | 0.731395 | — | — | — |
| ip_host_name.test | RUN | 0.213172 | 0.642503 | 1.204301 | 0.001554 | 0.001538 | 0.002250 |
| ip_host_name_select.test | RUN | 0.214445 | 0.645446 | 1.327345 | 0.001393 | 0.001497 | 0.002100 |
| ip_icmp.test | RUN | 0.931994 | 7.363338 | 8.406122 | 0.001555 | 0.002130 | 0.002335 |
| ip_icmp_select.test | RUN | 0.924756 | 7.900229 | 8.156615 | 0.001498 | 0.001828 | 0.001972 |
| ip_multicast.test | RUN | 0.557690 | 4.522211 | 4.983887 | 0.001750 | 0.002255 | 0.002414 |
| ip_multicast_select.test | RUN | 0.574163 | 4.518445 | 5.001312 | 0.001553 | 0.002444 | 0.002524 |
| ip_resolver_query_base.test | LINK | 0.140442 | 0.424588 | 0.586421 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.138232 | 0.432489 | 0.595337 | — | — | — |
| ip_tcp.test | RUN | 1.315935 | 12.994725 | 12.991441 | 0.002270 | 0.003308 | 0.003238 |
| ip_tcp_select.test | RUN | 1.328395 | 13.549622 | 12.779290 | 0.002068 | 0.003085 | 0.002730 |
| ip_udp.test | RUN | 0.989410 | 9.316994 | 8.966385 | 0.001623 | 0.002500 | 0.002392 |
| ip_udp_select.test | RUN | 0.973003 | 9.499238 | 8.731729 | 0.001601 | 0.002288 | 0.002350 |
| ip_unicast.test | RUN | 0.516938 | 4.042960 | 4.350730 | 0.001805 | 0.002352 | 0.002200 |
| ip_unicast_select.test | RUN | 0.522935 | 4.128438 | 4.386855 | 0.001882 | 0.002389 | 0.002396 |
| ip_v6_only.test | RUN | 0.870186 | 4.325736 | 4.692526 | 0.002178 | 0.001956 | 0.001884 |
| ip_v6_only_select.test | RUN | 0.874996 | 4.406624 | 4.609879 | 0.001952 | 0.002232 | 0.001834 |
| is_read_buffered.test | RUN | 0.641223 | 1.415306 | 2.676898 | 0.001712 | 0.002199 | 0.001999 |
| is_read_buffered_select.test | RUN | 0.660829 | 1.479772 | 2.723199 | 0.001785 | 0.002010 | 0.002170 |
| is_write_buffered.test | RUN | 0.641820 | 1.416929 | 2.612054 | 0.001792 | 0.002030 | 0.002197 |
| is_write_buffered_select.test | RUN | 0.652231 | 1.410007 | 2.701280 | 0.001848 | 0.001914 | 0.001988 |
| local_basic_endpoint.test | LINK | 0.341536 | 0.749346 | 1.433414 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.344119 | 0.767920 | 1.478714 | — | — | — |
| local_connect_pair.test | LINK | 0.809062 | 4.283240 | 4.414485 | — | — | — |
| local_connect_pair_select.test | LINK | 0.827175 | 4.169242 | 4.394872 | — | — | — |
| local_datagram_protocol.test | LINK | 1.042124 | 5.383590 | 5.901036 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.072043 | 5.468353 | 5.712201 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.046348 | 5.342298 | 5.765599 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.073991 | 5.452135 | 5.782364 | — | — | — |
| local_stream_protocol.test | LINK | 1.007662 | 5.075059 | 5.550566 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.025431 | 5.138798 | 5.457896 | — | — | — |
| placeholders.test | LINK | 0.202944 | 0.415446 | 0.654505 | — | — | — |
| placeholders_select.test | LINK | 0.200986 | 0.403977 | 0.660481 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.546187 | 1.173345 | 1.935941 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.580413 | 1.263793 | 2.489184 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.555695 | 1.156172 | 1.930970 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.583066 | 1.264866 | 2.424559 | — | — | — |
| posix_descriptor_base.test | LINK | 0.230116 | 0.455885 | 0.664998 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.228760 | 0.459516 | 0.620076 | — | — | — |
| posix_stream_descriptor.test | LINK | 1.026243 | 5.169512 | 5.437761 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.055616 | 5.250511 | 5.777703 | — | — | — |
| prepend.test | RUN | 0.824049 | 4.292494 | 4.434685 | 0.002170 | 0.002066 | 0.002244 |
| prepend_select.test | RUN | 0.830436 | 4.347128 | 4.380857 | 0.001997 | 0.001966 | 0.001873 |
| random_access_file.test | LINK | 0.510994 | 1.040574 | 1.462435 | — | — | — |
| random_access_file_select.test | LINK | 0.531804 | 1.112147 | 2.028640 | — | — | — |
| read.test | RUN | 2.465799 | 26.779884 | 24.351232 | 0.002794 | 0.002763 | 0.002977 |
| read_select.test | RUN | 2.494712 | 26.821908 | 24.508158 | 0.003102 | 0.002733 | 0.002685 |
| read_at.test | RUN | 2.509710 | 37.565793 | 33.521905 | 0.003676 | 0.003700 | 0.003427 |
| read_at_select.test | RUN | 2.526631 | 37.477805 | 33.810407 | 0.003223 | 0.003430 | 0.003130 |
| read_until.test | RUN | 1.306606 | 9.954968 | 8.642291 | 0.002459 | 0.001919 | 0.002438 |
| read_until_select.test | RUN | 1.349780 | 10.024034 | 9.061193 | 0.002210 | 0.002438 | 0.002512 |
| readable_pipe.test | LINK | 0.880706 | 4.167985 | 4.356569 | — | — | — |
| readable_pipe_select.test | LINK | 0.880767 | 4.386647 | 4.722429 | — | — | — |
| recycling_allocator.test | RUN | 0.278616 | 0.681555 | 0.849836 | 0.001813 | 0.001926 | 0.002084 |
| recycling_allocator_select.test | RUN | 0.282132 | 0.679646 | 0.919526 | 0.002300 | 0.001784 | 0.002245 |
| redirect_disposition.test | LINK | 1.101013 | 5.923375 | 6.722416 | — | — | — |
| redirect_disposition_select.test | LINK | 1.116633 | 5.893944 | 6.761357 | — | — | — |
| redirect_error.test | LINK | 1.008630 | 4.943654 | 5.658469 | — | — | — |
| redirect_error_select.test | LINK | 1.039875 | 4.944293 | 5.745080 | — | — | — |
| registered_buffer.test | LINK | 0.277987 | 0.536375 | 0.829941 | — | — | — |
| registered_buffer_select.test | LINK | 0.272978 | 0.546421 | 0.852735 | — | — | — |
| signal_set.test | RUN | 0.827683 | 4.170868 | 3.961368 | 0.002082 | 0.002172 | 0.002194 |
| signal_set_select.test | RUN | 0.858080 | 4.350569 | 4.450495 | 0.002186 | 0.002085 | 0.002374 |
| signal_set_base.test | LINK | 0.218051 | 0.424288 | 0.587340 | — | — | — |
| signal_set_base_select.test | LINK | 0.222644 | 0.448073 | 0.604633 | — | — | — |
| socket_base.test | RUN | 1.008171 | 6.313434 | 6.200227 | 0.002424 | 0.001984 | 0.002231 |
| socket_base_select.test | RUN | 1.025646 | 6.094173 | 6.158594 | 0.002448 | 0.002402 | 0.002355 |
| spawn.test | RUN | 1.684693 | 10.065884 | 10.182371 | 0.002396 | 0.002727 | 0.002679 |
| spawn_select.test | RUN | 1.666864 | 10.107054 | 10.367765 | 0.002560 | 0.002310 | 0.002497 |
| static_thread_pool.test | RUN | 0.513067 | 1.056202 | 1.425214 | 0.002012 | 0.002278 | 0.002260 |
| static_thread_pool_select.test | RUN | 0.509330 | 1.143527 | 2.038034 | 0.001965 | 0.002131 | 0.001926 |
| steady_timer.test | LINK | 0.539547 | 1.153321 | 2.092609 | — | — | — |
| steady_timer_select.test | LINK | 0.554386 | 1.180129 | 2.108218 | — | — | — |
| strand.test | RUN | 1.075253 | 5.638384 | 6.183031 | 0.002764 | 0.002688 | 0.003108 |
| strand_select.test | RUN | 1.081404 | 5.552346 | 6.153584 | 0.002485 | 0.002822 | 0.003018 |
| stream_file.test | LINK | 0.529650 | 1.035998 | 1.538333 | — | — | — |
| stream_file_select.test | LINK | 0.540562 | 1.013397 | 2.057710 | — | — | — |
| streambuf.test | RUN | 0.302524 | 0.559836 | 1.099568 | 0.001473 | 0.002142 | 0.001934 |
| streambuf_select.test | RUN | 0.222349 | 0.557459 | 1.083667 | 0.001507 | 0.001542 | 0.002412 |
| system_timer.test | LINK | 0.627746 | 3.543225 | 3.895482 | — | — | — |
| system_timer_select.test | LINK | 0.629100 | 3.498036 | 3.697372 | — | — | — |
| system_context.test | LINK | 0.309024 | 0.656965 | 0.863172 | — | — | — |
| system_context_select.test | LINK | 0.319213 | 0.703957 | 1.125793 | — | — | — |
| system_executor.test | LINK | 0.390354 | 2.052085 | 1.638519 | — | — | — |
| system_executor_select.test | LINK | 0.406002 | 1.996783 | 1.794339 | — | — | — |
| this_coro.test | LINK | 0.119468 | 0.253659 | 0.344878 | — | — | — |
| this_coro_select.test | LINK | 0.119486 | 0.280746 | 0.336947 | — | — | — |
| thread_pool.test | RUN | 0.454472 | 3.944833 | 2.095943 | 0.003425 | 0.003561 | 0.004877 |
| thread_pool_select.test | RUN | 0.471679 | 4.032814 | 3.462492 | 0.003199 | 0.003706 | 0.004312 |
| time_traits.test | LINK | 0.258282 | 0.843385 | 1.315607 | — | — | — |
| time_traits_select.test | LINK | 0.264195 | 0.851019 | 1.301525 | — | — | — |
| ts_buffer.test | LINK | 0.253967 | 0.924700 | 1.276213 | — | — | — |
| ts_buffer_select.test | LINK | 0.252141 | 0.927857 | 1.260433 | — | — | — |
| ts_executor.test | LINK | 0.359961 | 1.273058 | 2.006347 | — | — | — |
| ts_executor_select.test | LINK | 0.379000 | 1.319749 | 2.540365 | — | — | — |
| ts_internet.test | LINK | 0.387933 | 1.365116 | 2.611963 | — | — | — |
| ts_internet_select.test | LINK | 0.407276 | 1.375948 | 2.655855 | — | — | — |
| ts_io_context.test | LINK | 0.324524 | 1.062480 | 1.532760 | — | — | — |
| ts_io_context_select.test | LINK | 0.329052 | 1.124053 | 2.052239 | — | — | — |
| ts_net.test | LINK | 0.462273 | 1.616009 | 3.175506 | — | — | — |
| ts_net_select.test | LINK | 0.465494 | 1.665657 | 3.255181 | — | — | — |
| ts_netfwd.test | LINK | 0.461656 | 1.605058 | 3.209694 | — | — | — |
| ts_netfwd_select.test | LINK | 0.472463 | 1.664389 | 3.175344 | — | — | — |
| ts_socket.test | LINK | 0.370229 | 1.288103 | 2.405538 | — | — | — |
| ts_socket_select.test | LINK | 0.385668 | 1.334818 | 2.575990 | — | — | — |
| ts_timer.test | LINK | 0.332538 | 1.135994 | 2.174776 | — | — | — |
| ts_timer_select.test | LINK | 0.347882 | 1.191321 | 2.091859 | — | — | — |
| use_awaitable.test | LINK | 0.119035 | 0.394122 | 0.587937 | — | — | — |
| use_awaitable_select.test | LINK | 0.137939 | 0.384813 | 0.558347 | — | — | — |
| wait_traits.test | LINK | 0.186263 | 0.398316 | 0.569529 | — | — | — |
| wait_traits_select.test | LINK | 0.192242 | 0.381759 | 0.605131 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.190135 | 0.388232 | 0.576162 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.193531 | 0.393316 | 0.591533 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.196592 | 0.379114 | 0.559113 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.189291 | 0.394973 | 0.603634 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.189123 | 0.383822 | 0.574312 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.186522 | 0.387736 | 0.602136 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.190135 | 0.392788 | 0.572400 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.191314 | 0.389491 | 0.588447 | — | — | — |
| windows_object_handle.test | LINK | 0.501739 | 1.037796 | 1.497858 | — | — | — |
| windows_object_handle_select.test | LINK | 0.535018 | 1.112227 | 2.047992 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.517450 | 1.100248 | 1.731480 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.560795 | 1.189852 | 2.242515 | — | — | — |
| windows_random_access_handle.test | LINK | 0.500169 | 1.058404 | 1.558649 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.522483 | 1.092396 | 2.049496 | — | — | — |
| windows_stream_handle.test | LINK | 0.505434 | 1.090712 | 1.590343 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.535131 | 1.145231 | 1.998368 | — | — | — |
| writable_pipe.test | LINK | 0.865991 | 4.160962 | 4.480006 | — | — | — |
| writable_pipe_select.test | LINK | 0.905517 | 4.402906 | 4.887031 | — | — | — |
| write.test | RUN | 2.489029 | 21.576961 | 23.763258 | 0.002950 | 0.002751 | 0.003060 |
| write_select.test | RUN | 2.512879 | 21.669137 | 23.904054 | 0.002877 | 0.002870 | 0.002636 |
| write_at.test | RUN | 2.581799 | 30.056795 | 30.670370 | 0.003444 | 0.003333 | 0.003028 |
| write_at_select.test | RUN | 2.572587 | 29.958999 | 30.748599 | 0.003093 | 0.002992 | 0.003300 |
| any_executor.test | RUN | 1.039353 | 10.458429 | 8.788439 | 0.002643 | 0.002842 | 0.002556 |
| blocking.test | RUN | 2.845109 | 12.431163 | 19.618786 | 0.008862 | 0.007897 | 0.008712 |
| blocking_adaptation.test | RUN | 1.440628 | 5.532620 | 9.039928 | 0.004777 | 0.004246 | 0.004650 |
| context_as.test | RUN | 0.684173 | 3.830992 | 3.038137 | 0.002282 | 0.002118 | 0.002307 |
| executor.test | RUN | 0.200836 | 0.395559 | 0.629996 | 0.002062 | 0.002188 | 0.001976 |
| inline_exception_handling.test | RUN | 2.596983 | 11.429582 | 19.878146 | 0.005640 | 0.005671 | 0.005793 |
| invocable_archetype.test | RUN | 0.209347 | 0.407388 | 0.597306 | 0.002020 | 0.002115 | 0.002298 |
| mapping.test | RUN | 2.556808 | 11.922481 | 18.559224 | 0.006061 | 0.005747 | 0.006127 |
| outstanding_work.test | RUN | 1.315652 | 5.254882 | 9.062471 | 0.004576 | 0.004156 | 0.004898 |
| prefer_only.test | RUN | 0.403981 | 2.206093 | 2.070037 | 0.002302 | 0.002176 | 0.002329 |
| relationship.test | RUN | 1.004370 | 4.911444 | 8.936098 | 0.003339 | 0.004181 | 0.004863 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.011× | 1.001×, 1.020× | 0.985× |
| clang | 1.013× | 1.011×, 1.016× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001955s | 0.002066s | 0.002085s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001970s | 0.002004s | 0.002052s | byte equality observed |
| any_completion_handler.test | 8 | 0.001517s | 0.001543s | 0.001566s | byte equality observed |
| any_completion_handler_select.test | 9 | 0.001539s | 0.001513s | 0.001582s | byte equality observed |
| any_io_executor.test | 4 | 0.001966s | 0.002004s | 0.002040s | byte equality observed |
| any_io_executor_select.test | 4 | 0.001920s | 0.001922s | 0.002011s | byte equality observed |
| append.test | 8 | 0.001441s | 0.001466s | 0.001469s | byte equality observed |
| append_select.test | 6 | 0.001410s | 0.001436s | 0.001452s | byte equality observed |
| as_tuple.test | 7 | 0.001553s | 0.001555s | 0.001601s | byte equality observed |
| as_tuple_select.test | 6 | 0.001480s | 0.001483s | 0.001508s | byte equality observed |
| bind_allocator.test | 1 | 0.001899s | 0.001963s | 0.001954s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001636s | 0.001677s | 0.001565s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001336s | 0.001331s | 0.001387s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001218s | 0.001235s | 0.001252s | byte equality observed |
| bind_executor.test | 1 | 0.001883s | 0.001903s | 0.001999s | byte equality observed |
| bind_executor_select.test | 1 | 0.002167s | 0.002117s | 0.002151s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001318s | 0.001333s | 0.001301s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001324s | 0.001351s | 0.001278s | byte equality observed |
| buffer.test | 10 | 0.001237s | 0.001277s | 0.001281s | byte equality observed |
| buffer_select.test | 10 | 0.001255s | 0.001298s | 0.001287s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001629s | 0.001638s | 0.001619s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001654s | 0.001603s | 0.001626s | byte equality observed |
| buffered_stream.test | 10 | 0.001610s | 0.001594s | 0.001651s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001609s | 0.001583s | 0.001610s | byte equality observed |
| buffered_write_stream.test | 9 | 0.001597s | 0.001645s | 0.001613s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001567s | 0.001623s | 0.001607s | byte equality observed |
| buffers_iterator.test | 10 | 0.001257s | 0.001242s | 0.001235s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001232s | 0.001182s | 0.001191s | byte equality observed |
| cancel_after.test | 1 | 0.003719s | 0.003576s | 0.003818s | byte equality observed |
| cancel_after_select.test | 1 | 0.003081s | 0.003089s | 0.003292s | byte equality observed |
| cancel_at.test | 1 | 0.003848s | 0.003930s | 0.004132s | byte equality observed |
| cancel_at_select.test | 1 | 0.003653s | 0.003704s | 0.003913s | byte equality observed |
| co_composed.test | 10 | 0.001214s | 0.001252s | 0.001317s | byte equality observed |
| co_composed_select.test | 10 | 0.001211s | 0.001178s | 0.001214s | byte equality observed |
| compose.test | 1 | 0.001909s | 0.001984s | 0.002005s | byte equality observed |
| compose_select.test | 1 | 0.001610s | 0.001558s | 0.001609s | byte equality observed |
| composed.test | 1 | 0.002206s | 0.002230s | 0.002208s | byte equality observed |
| composed_select.test | 1 | 0.001747s | 0.001671s | 0.001754s | byte equality observed |
| config.test | 8 | 0.001291s | 0.001322s | 0.001325s | byte equality observed |
| config_select.test | 10 | 0.001315s | 0.001345s | 0.001318s | byte equality observed |
| connect_pipe.test | 10 | 0.001323s | 0.001341s | 0.001328s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001357s | 0.001425s | 0.001344s | byte equality observed |
| consign.test | 10 | 0.001288s | 0.001332s | 0.001296s | byte equality observed |
| consign_select.test | 10 | 0.001177s | 0.001225s | 0.001254s | byte equality observed |
| deadline_timer.test | 1 | 0.002662s | 0.002746s | 0.002680s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002417s | 0.002466s | 0.002478s | byte equality observed |
| deferred.test | 10 | 0.001148s | 0.001152s | 0.001153s | byte equality observed |
| deferred_select.test | 10 | 0.001091s | 0.001112s | 0.001120s | byte equality observed |
| disposition.test | 10 | 0.001141s | 0.001177s | 0.001178s | byte equality observed |
| disposition_select.test | 10 | 0.001165s | 0.001166s | 0.001191s | byte equality observed |
| error.test | 10 | 0.001142s | 0.001156s | 0.001171s | byte equality observed |
| error_select.test | 10 | 0.001135s | 0.001153s | 0.001168s | byte equality observed |
| inline_executor.test | 10 | 0.001148s | 0.001143s | 0.001171s | byte equality observed |
| inline_executor_select.test | 10 | 0.001147s | 0.001150s | 0.001164s | byte equality observed |
| inline_or_executor.test | 10 | 0.001151s | 0.001178s | 0.001180s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001162s | 0.001174s | 0.001188s | byte equality observed |
| io_context.test | 1 | 0.002150s | 0.002146s | 0.002230s | byte equality observed |
| io_context_select.test | 1 | 0.002527s | 0.002488s | 0.002524s | byte equality observed |
| io_context_strand.test | 1 | 0.002527s | 0.002489s | 0.002573s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002254s | 0.002207s | 0.002322s | byte equality observed |
| ip_host_name.test | 10 | 0.001177s | 0.001169s | 0.001162s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001124s | 0.001118s | 0.001110s | byte equality observed |
| ip_icmp.test | 10 | 0.001167s | 0.001148s | 0.001125s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001165s | 0.001150s | 0.001146s | byte equality observed |
| ip_multicast.test | 10 | 0.001259s | 0.001229s | 0.001243s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001225s | 0.001203s | 0.001223s | byte equality observed |
| ip_tcp.test | 10 | 0.001746s | 0.001733s | 0.001758s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001673s | 0.001701s | 0.001689s | byte equality observed |
| ip_udp.test | 10 | 0.001281s | 0.001341s | 0.001269s | byte equality observed |
| ip_udp_select.test | 10 | 0.001262s | 0.001363s | 0.001276s | byte equality observed |
| ip_unicast.test | 10 | 0.001225s | 0.001339s | 0.001229s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001195s | 0.001355s | 0.001215s | byte equality observed |
| ip_v6_only.test | 10 | 0.001227s | 0.001358s | 0.001225s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001201s | 0.001337s | 0.001211s | byte equality observed |
| is_read_buffered.test | 10 | 0.001144s | 0.001239s | 0.001146s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001215s | 0.001242s | 0.001243s | byte equality observed |
| is_write_buffered.test | 10 | 0.001298s | 0.001279s | 0.001225s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001283s | 0.001249s | 0.001208s | byte equality observed |
| prepend.test | 10 | 0.001335s | 0.001303s | 0.001348s | byte equality observed |
| prepend_select.test | 10 | 0.001328s | 0.001342s | 0.001284s | byte equality observed |
| read.test | 10 | 0.001761s | 0.001735s | 0.001729s | byte equality observed |
| read_at.test | 9 | 0.002183s | 0.002230s | 0.002180s | byte equality observed |
| read_at_select.test | 9 | 0.002203s | 0.002259s | 0.002158s | byte equality observed |
| read_select.test | 10 | 0.001760s | 0.001790s | 0.001741s | byte equality observed |
| read_until.test | 10 | 0.001486s | 0.001438s | 0.001432s | byte equality observed |
| read_until_select.test | 10 | 0.001495s | 0.001493s | 0.001490s | byte equality observed |
| recycling_allocator.test | 10 | 0.001233s | 0.001266s | 0.001237s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001240s | 0.001229s | 0.001253s | byte equality observed |
| signal_set.test | 10 | 0.001250s | 0.001310s | 0.001331s | byte equality observed |
| signal_set_select.test | 10 | 0.001248s | 0.001257s | 0.001272s | byte equality observed |
| socket_base.test | 10 | 0.001377s | 0.001421s | 0.001416s | byte equality observed |
| socket_base_select.test | 10 | 0.001403s | 0.001367s | 0.001430s | byte equality observed |
| spawn.test | 10 | 0.001498s | 0.001483s | 0.001524s | byte equality observed |
| spawn_select.test | 10 | 0.001485s | 0.001449s | 0.001543s | byte equality observed |
| static_thread_pool.test | 10 | 0.001249s | 0.001244s | 0.001267s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001183s | 0.001226s | 0.001213s | byte equality observed |
| strand.test | 1 | 0.002322s | 0.002216s | 0.002521s | byte equality observed |
| strand_select.test | 1 | 0.001917s | 0.001913s | 0.001949s | byte equality observed |
| streambuf.test | 10 | 0.001264s | 0.001263s | 0.001259s | byte equality observed |
| streambuf_select.test | 10 | 0.001234s | 0.001289s | 0.001312s | byte equality observed |
| thread_pool.test | 8 | 0.002923s | 0.002869s | 0.002962s | byte equality observed |
| thread_pool_select.test | 8 | 0.002894s | 0.002865s | 0.003016s | byte equality observed |
| write.test | 10 | 0.001847s | 0.001769s | 0.001901s | byte equality observed |
| write_at.test | 10 | 0.001942s | 0.001971s | 0.001914s | byte equality observed |
| write_at_select.test | 10 | 0.001993s | 0.001965s | 0.001860s | byte equality observed |
| write_select.test | 9 | 0.001757s | 0.001772s | 0.001815s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
