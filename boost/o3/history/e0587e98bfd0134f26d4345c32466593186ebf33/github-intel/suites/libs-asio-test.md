# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.619788 | 3.373513 | 2.888865 | 0.001820 | 0.001618 | 0.001678 |
| any_completion_executor_select.test | RUN | 0.630567 | 3.421601 | 3.032359 | 0.001673 | 0.001676 | 0.001725 |
| any_completion_handler.test | RUN | 0.599344 | 3.098965 | 2.641323 | 0.001353 | 0.001317 | 0.001238 |
| any_completion_handler_select.test | RUN | 0.603537 | 3.132726 | 2.860710 | 0.001230 | 0.001380 | 0.001392 |
| any_io_executor.test | RUN | 0.642006 | 3.628692 | 3.209841 | 0.001587 | 0.001754 | 0.001801 |
| any_io_executor_select.test | RUN | 0.648304 | 3.633717 | 3.293991 | 0.001339 | 0.001590 | 0.001629 |
| append.test | RUN | 0.512213 | 2.917872 | 2.393049 | 0.001081 | 0.001335 | 0.001359 |
| append_select.test | RUN | 0.522692 | 2.980506 | 2.389732 | 0.001201 | 0.001259 | 0.001084 |
| as_tuple.test | RUN | 0.663602 | 3.521476 | 3.352808 | 0.001420 | 0.001522 | 0.001501 |
| as_tuple_select.test | RUN | 0.669085 | 3.474521 | 3.328884 | 0.001109 | 0.001331 | 0.001219 |
| associated_allocator.test | LINK | 0.123806 | 0.289813 | 0.350405 | — | — | — |
| associated_allocator_select.test | LINK | 0.123427 | 0.290469 | 0.361463 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.133907 | 0.311101 | 0.382476 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.135746 | 0.312625 | 0.404832 | — | — | — |
| associated_executor.test | LINK | 0.203970 | 0.545665 | 0.634203 | — | — | — |
| associated_executor_select.test | LINK | 0.204314 | 0.541488 | 0.642781 | — | — | — |
| associated_immediate_executor.test | LINK | 0.184289 | 0.508749 | 0.604146 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.188417 | 0.505096 | 0.566470 | — | — | — |
| associator.test | LINK | 0.100639 | 0.231500 | 0.297774 | — | — | — |
| associator_select.test | LINK | 0.101659 | 0.239105 | 0.290779 | — | — | — |
| awaitable.test | LINK | 0.100249 | 0.234457 | 0.281538 | — | — | — |
| awaitable_select.test | LINK | 0.099919 | 0.238648 | 0.283578 | — | — | — |
| basic_datagram_socket.test | LINK | 0.326943 | 0.759930 | 1.101500 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.328620 | 0.775029 | 1.123741 | — | — | — |
| basic_deadline_timer.test | LINK | 0.382750 | 0.878848 | 1.252599 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.393473 | 0.912938 | 1.280254 | — | — | — |
| basic_file.test | LINK | 0.102895 | 0.235805 | 0.290931 | — | — | — |
| basic_file_select.test | LINK | 0.103297 | 0.239029 | 0.293179 | — | — | — |
| basic_random_access_file.test | LINK | 0.102987 | 0.235704 | 0.296227 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.102283 | 0.235227 | 0.289230 | — | — | — |
| basic_raw_socket.test | LINK | 0.329657 | 0.770781 | 1.100272 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.334430 | 0.778723 | 1.133051 | — | — | — |
| basic_readable_pipe.test | LINK | 0.321234 | 0.733185 | 0.943488 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.330420 | 0.771285 | 1.147871 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.323244 | 0.762767 | 1.097803 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.337662 | 0.785023 | 1.131390 | — | — | — |
| basic_signal_set.test | LINK | 0.304007 | 0.707855 | 0.863463 | — | — | — |
| basic_signal_set_select.test | LINK | 0.323718 | 0.743025 | 1.073775 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.327391 | 0.762751 | 1.106834 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.338570 | 0.777676 | 1.130639 | — | — | — |
| basic_stream_file.test | LINK | 0.103238 | 0.241292 | 0.297388 | — | — | — |
| basic_stream_file_select.test | LINK | 0.097943 | 0.245331 | 0.289545 | — | — | — |
| basic_stream_socket.test | LINK | 0.327342 | 0.760051 | 1.101573 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.333056 | 0.769126 | 1.127094 | — | — | — |
| basic_streambuf.test | LINK | 0.156071 | 0.343586 | 0.420782 | — | — | — |
| basic_streambuf_select.test | LINK | 0.154179 | 0.348154 | 0.431159 | — | — | — |
| basic_waitable_timer.test | LINK | 0.296814 | 0.715471 | 1.039751 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.314408 | 0.739949 | 1.049420 | — | — | — |
| basic_writable_pipe.test | LINK | 0.316175 | 0.736312 | 0.963458 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.323120 | 0.780430 | 1.157245 | — | — | — |
| bind_allocator.test | RUN | 0.557599 | 2.950739 | 2.599151 | 0.001583 | 0.001823 | 0.001650 |
| bind_allocator_select.test | RUN | 0.564738 | 3.017492 | 2.590037 | 0.001120 | 0.001287 | 0.001191 |
| bind_cancellation_slot.test | RUN | 0.563978 | 3.037663 | 2.670853 | 0.001110 | 0.001008 | 0.000956 |
| bind_cancellation_slot_select.test | RUN | 0.579512 | 2.982455 | 2.538931 | 0.000859 | 0.001165 | 0.000990 |
| bind_executor.test | RUN | 0.379889 | 2.045421 | 1.667929 | 0.001455 | 0.001587 | 0.001636 |
| bind_executor_select.test | RUN | 0.385198 | 2.065068 | 1.636792 | 0.001265 | 0.001478 | 0.001444 |
| bind_immediate_executor.test | RUN | 0.288209 | 1.690509 | 1.054255 | 0.000930 | 0.000998 | 0.000894 |
| bind_immediate_executor_select.test | RUN | 0.300046 | 1.647172 | 1.143442 | 0.000900 | 0.000976 | 0.000819 |
| buffer.test | RUN | 0.188660 | 0.693783 | 0.611923 | 0.000878 | 0.000947 | 0.000822 |
| buffer_select.test | RUN | 0.185706 | 0.692332 | 0.613938 | 0.000880 | 0.000906 | 0.000850 |
| buffer_registration.test | LINK | 0.127724 | 0.344391 | 0.359499 | — | — | — |
| buffer_registration_select.test | LINK | 0.132401 | 0.341243 | 0.358383 | — | — | — |
| buffered_read_stream.test | RUN | 0.662604 | 4.507391 | 3.733381 | 0.001161 | 0.001581 | 0.001587 |
| buffered_read_stream_select.test | RUN | 0.678583 | 4.613672 | 3.609706 | 0.001189 | 0.001639 | 0.001555 |
| buffered_stream.test | RUN | 0.946623 | 7.204707 | 6.637830 | 0.001536 | 0.001634 | 0.001575 |
| buffered_stream_select.test | RUN | 0.981970 | 7.203977 | 6.453994 | 0.001607 | 0.001574 | 0.001654 |
| buffered_write_stream.test | RUN | 1.164720 | 6.264265 | 5.729159 | 0.001805 | 0.001664 | 0.001585 |
| buffered_write_stream_select.test | RUN | 1.168381 | 6.352591 | 5.508290 | 0.001426 | 0.001638 | 0.001648 |
| buffers_iterator.test | RUN | 0.288652 | 0.548153 | 0.878733 | 0.001166 | 0.001196 | 0.001099 |
| buffers_iterator_select.test | RUN | 0.283484 | 0.545075 | 0.879522 | 0.001160 | 0.001202 | 0.001202 |
| cancel_after.test | RUN | 0.885842 | 4.898837 | 4.097763 | 0.002686 | 0.003471 | 0.003770 |
| cancel_after_select.test | RUN | 0.907013 | 4.829663 | 4.087712 | 0.002568 | 0.003358 | 0.003196 |
| cancel_at.test | RUN | 0.754737 | 4.374873 | 4.091257 | 0.002347 | 0.002854 | 0.002961 |
| cancel_at_select.test | RUN | 0.768819 | 4.266498 | 3.985897 | 0.002232 | 0.002751 | 0.002856 |
| cancellation_signal.test | LINK | 0.091177 | 0.205068 | 0.263693 | — | — | — |
| cancellation_signal_select.test | LINK | 0.092900 | 0.202389 | 0.302337 | — | — | — |
| cancellation_state.test | LINK | 0.090602 | 0.203516 | 0.365029 | — | — | — |
| cancellation_state_select.test | LINK | 0.106794 | 0.199592 | 0.366073 | — | — | — |
| cancellation_type.test | LINK | 0.103353 | 0.160508 | 0.290024 | — | — | — |
| cancellation_type_select.test | LINK | 0.103524 | 0.159365 | 0.292633 | — | — | — |
| co_composed.test | RUN | 0.103686 | 0.159426 | 0.291931 | 0.001157 | 0.001304 | 0.001154 |
| co_composed_select.test | RUN | 0.101505 | 0.161093 | 0.291630 | 0.001249 | 0.001237 | 0.001152 |
| co_spawn.test | LINK | 0.102998 | 0.234075 | 0.285587 | — | — | — |
| co_spawn_select.test | LINK | 0.103883 | 0.232075 | 0.289790 | — | — | — |
| completion_condition.test | LINK | 0.132591 | 0.368006 | 0.389383 | — | — | — |
| completion_condition_select.test | LINK | 0.127272 | 0.364259 | 0.395464 | — | — | — |
| compose.test | RUN | 0.700180 | 3.738180 | 3.351283 | 0.001610 | 0.001431 | 0.001773 |
| compose_select.test | RUN | 0.714342 | 3.679039 | 3.319469 | 0.001421 | 0.001881 | 0.001861 |
| composed.test | RUN | 0.702181 | 3.694853 | 3.242441 | 0.001268 | 0.001454 | 0.001471 |
| composed_select.test | RUN | 0.673141 | 3.651310 | 3.261919 | 0.001145 | 0.001438 | 0.001369 |
| config.test | RUN | 0.356161 | 2.425397 | 1.414549 | 0.001421 | 0.001354 | 0.001251 |
| config_select.test | RUN | 0.393176 | 2.508205 | 1.655332 | 0.001326 | 0.001308 | 0.001350 |
| connect.test | LINK | 1.266995 | 7.929360 | 6.962815 | — | — | — |
| connect_select.test | LINK | 1.288337 | 7.901502 | 6.988706 | — | — | — |
| connect_pipe.test | RUN | 0.590643 | 2.955836 | 2.569644 | 0.001250 | 0.001364 | 0.001303 |
| connect_pipe_select.test | RUN | 0.614648 | 3.063211 | 2.755795 | 0.001195 | 0.001517 | 0.001360 |
| consign.test | RUN | 0.502922 | 2.899788 | 2.383871 | 0.001312 | 0.001384 | 0.001343 |
| consign_select.test | RUN | 0.515846 | 2.977242 | 2.353424 | 0.001265 | 0.001278 | 0.001175 |
| coroutine.test | LINK | 0.112488 | 0.281849 | 0.332862 | — | — | — |
| coroutine_select.test | LINK | 0.107715 | 0.280785 | 0.334244 | — | — | — |
| deadline_timer.test | RUN | 0.746238 | 3.830846 | 3.400957 | 0.002511 | 0.002550 | 0.002932 |
| deadline_timer_select.test | RUN | 0.757841 | 3.818130 | 3.474840 | 0.002386 | 0.002853 | 0.002642 |
| deferred.test | RUN | 0.114076 | 0.252747 | 0.320641 | 0.001282 | 0.001212 | 0.001173 |
| deferred_select.test | RUN | 0.117254 | 0.263598 | 0.314683 | 0.001127 | 0.001250 | 0.001339 |
| detached.test | LINK | 0.127733 | 0.289348 | 0.357168 | — | — | — |
| detached_select.test | LINK | 0.124817 | 0.291109 | 0.360516 | — | — | — |
| disposition.test | RUN | 0.162871 | 0.697680 | 0.638047 | 0.000916 | 0.001287 | 0.001364 |
| disposition_select.test | RUN | 0.152961 | 0.698021 | 0.668989 | 0.000873 | 0.001312 | 0.001220 |
| error.test | RUN | 0.117591 | 0.676381 | 0.600354 | 0.000883 | 0.001287 | 0.001226 |
| error_select.test | RUN | 0.112698 | 0.670228 | 0.602711 | 0.000864 | 0.001276 | 0.001389 |
| file_base.test | LINK | 0.140240 | 0.544535 | 0.635281 | — | — | — |
| file_base_select.test | LINK | 0.138268 | 0.547688 | 0.540998 | — | — | — |
| fwd_first.test | LINK | 0.330421 | 0.908193 | 1.218274 | — | — | — |
| fwd_last.test | LINK | 0.333663 | 0.818287 | 1.229700 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.121787 | 0.317641 | 0.455299 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.120907 | 0.316689 | 0.425743 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.563234 | 2.992518 | 2.633333 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.553269 | 3.077913 | 2.525623 | — | — | — |
| generic_raw_protocol.test | LINK | 0.562499 | 2.978951 | 2.430280 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.558555 | 3.057154 | 2.384893 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.479056 | 2.528476 | 2.061199 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.479059 | 2.566890 | 2.045084 | — | — | — |
| generic_stream_protocol.test | LINK | 0.517137 | 2.726682 | 2.211438 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.511708 | 2.784197 | 2.206114 | — | — | — |
| high_resolution_timer.test | LINK | 0.209708 | 0.471522 | 0.637916 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.211718 | 0.488621 | 0.652397 | — | — | — |
| immediate.test | LINK | 0.142320 | 0.362544 | 0.395644 | — | — | — |
| immediate_select.test | LINK | 0.138233 | 0.364072 | 0.388018 | — | — | — |
| inline_executor.test | RUN | 0.175503 | 0.572163 | 0.591698 | 0.000905 | 0.000954 | 0.000847 |
| inline_executor_select.test | RUN | 0.171154 | 0.576253 | 0.590364 | 0.000897 | 0.000948 | 0.000916 |
| inline_or_executor.test | RUN | 0.305364 | 1.745581 | 1.188609 | 0.000918 | 0.001003 | 0.000919 |
| inline_or_executor_select.test | RUN | 0.315295 | 1.795039 | 1.286562 | 0.000906 | 0.000932 | 0.000870 |
| io_context.test | RUN | 0.452841 | 2.663008 | 2.114815 | 0.001666 | 0.001923 | 0.001784 |
| io_context_select.test | RUN | 0.465024 | 2.609869 | 2.080893 | 0.001414 | 0.001735 | 0.001721 |
| io_context_strand.test | RUN | 0.416293 | 2.281157 | 1.826061 | 0.001627 | 0.001799 | 0.001709 |
| io_context_strand_select.test | RUN | 0.420133 | 2.260880 | 1.826908 | 0.001378 | 0.001740 | 0.001745 |
| ip_address.test | LINK | 0.148450 | 0.513194 | 0.503925 | — | — | — |
| ip_address_select.test | LINK | 0.151318 | 0.512874 | 0.515059 | — | — | — |
| ip_address_v4.test | LINK | 0.150446 | 0.544231 | 0.731824 | — | — | — |
| ip_address_v4_select.test | LINK | 0.148411 | 0.544238 | 0.907384 | — | — | — |
| ip_address_v6.test | LINK | 0.197078 | 0.713004 | 1.103502 | — | — | — |
| ip_address_v6_select.test | LINK | 0.192552 | 0.712944 | 1.092219 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.127405 | 0.336023 | 0.709493 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.122683 | 0.335943 | 0.716758 | — | — | — |
| ip_basic_resolver.test | LINK | 0.208308 | 0.568253 | 1.067163 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.213256 | 0.501010 | 1.079981 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.068083 | 0.233244 | 0.301263 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.067215 | 0.202416 | 0.295665 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.125928 | 0.492560 | 0.667504 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.121825 | 0.495616 | 0.681879 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.116385 | 0.474421 | 0.658992 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.118587 | 0.476474 | 0.656516 | — | — | — |
| ip_host_name.test | RUN | 0.131980 | 0.637662 | 0.745447 | 0.000913 | 0.001231 | 0.001263 |
| ip_host_name_select.test | RUN | 0.131658 | 0.631742 | 0.755165 | 0.000879 | 0.001228 | 0.001207 |
| ip_icmp.test | RUN | 0.691820 | 6.401099 | 4.990919 | 0.000907 | 0.001537 | 0.001310 |
| ip_icmp_select.test | RUN | 0.693719 | 6.520992 | 4.863434 | 0.000933 | 0.001428 | 0.001411 |
| ip_multicast.test | RUN | 0.399443 | 3.124923 | 2.812314 | 0.001031 | 0.001437 | 0.001411 |
| ip_multicast_select.test | RUN | 0.407733 | 3.088412 | 2.791712 | 0.000970 | 0.001409 | 0.001237 |
| ip_resolver_query_base.test | LINK | 0.080997 | 0.263973 | 0.311485 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.080620 | 0.263749 | 0.313505 | — | — | — |
| ip_tcp.test | RUN | 1.043456 | 9.435156 | 7.838895 | 0.001274 | 0.001688 | 0.001992 |
| ip_tcp_select.test | RUN | 1.047525 | 9.835601 | 7.657753 | 0.001199 | 0.001873 | 0.001776 |
| ip_udp.test | RUN | 0.733487 | 6.712468 | 5.322981 | 0.001065 | 0.001561 | 0.001512 |
| ip_udp_select.test | RUN | 0.733460 | 6.891882 | 5.210587 | 0.000982 | 0.001445 | 0.001628 |
| ip_unicast.test | RUN | 0.356678 | 2.862720 | 2.445982 | 0.001008 | 0.001343 | 0.000951 |
| ip_unicast_select.test | RUN | 0.357072 | 2.844511 | 2.423333 | 0.000917 | 0.001392 | 0.001278 |
| ip_v6_only.test | RUN | 0.368303 | 2.935751 | 2.537089 | 0.001017 | 0.001320 | 0.001386 |
| ip_v6_only_select.test | RUN | 0.371327 | 3.019112 | 2.531200 | 0.000920 | 0.001457 | 0.001345 |
| is_read_buffered.test | RUN | 0.244432 | 0.872159 | 1.292958 | 0.000899 | 0.001199 | 0.001276 |
| is_read_buffered_select.test | RUN | 0.244494 | 0.886133 | 1.329749 | 0.000893 | 0.001343 | 0.001136 |
| is_write_buffered.test | RUN | 0.240314 | 0.875843 | 1.283718 | 0.000875 | 0.001256 | 0.001361 |
| is_write_buffered_select.test | RUN | 0.246031 | 0.879265 | 1.307326 | 0.000877 | 0.001373 | 0.001200 |
| local_basic_endpoint.test | LINK | 0.117634 | 0.487545 | 0.670014 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.119777 | 0.484087 | 0.669769 | — | — | — |
| local_connect_pair.test | LINK | 0.330807 | 2.910521 | 2.346678 | — | — | — |
| local_connect_pair_select.test | LINK | 0.335781 | 2.905712 | 2.321811 | — | — | — |
| local_datagram_protocol.test | LINK | 0.472433 | 3.851188 | 3.338864 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.474870 | 3.849119 | 3.271778 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.483995 | 3.745911 | 3.317066 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.477380 | 3.820258 | 3.289847 | — | — | — |
| local_stream_protocol.test | LINK | 0.443085 | 3.585805 | 3.141017 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.450825 | 3.584068 | 3.097799 | — | — | — |
| placeholders.test | LINK | 0.073337 | 0.263857 | 0.329074 | — | — | — |
| placeholders_select.test | LINK | 0.072739 | 0.263150 | 0.324524 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.212576 | 0.739217 | 0.973877 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.214778 | 0.784250 | 1.183963 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.214407 | 0.738010 | 0.979133 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.215259 | 0.778562 | 1.182286 | — | — | — |
| posix_descriptor_base.test | LINK | 0.081609 | 0.275405 | 0.321886 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.083312 | 0.278987 | 0.324470 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.445780 | 3.619215 | 3.076524 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.461065 | 3.691233 | 3.151373 | — | — | — |
| prepend.test | RUN | 0.343734 | 2.916272 | 2.421518 | 0.000954 | 0.001387 | 0.001417 |
| prepend_select.test | RUN | 0.345387 | 2.986359 | 2.411152 | 0.000932 | 0.001389 | 0.001221 |
| random_access_file.test | LINK | 0.215862 | 0.665336 | 0.794452 | — | — | — |
| random_access_file_select.test | LINK | 0.259127 | 0.710462 | 0.981852 | — | — | — |
| read.test | RUN | 2.779900 | 18.212315 | 14.037448 | 0.001854 | 0.001708 | 0.001788 |
| read_select.test | RUN | 2.784163 | 18.193436 | 14.210385 | 0.001935 | 0.001962 | 0.001954 |
| read_at.test | RUN | 2.679479 | 23.984364 | 18.898329 | 0.002104 | 0.002259 | 0.002290 |
| read_at_select.test | RUN | 2.678538 | 24.011585 | 19.057622 | 0.001833 | 0.002307 | 0.001956 |
| read_until.test | RUN | 1.187716 | 7.200475 | 5.248584 | 0.001391 | 0.001587 | 0.001512 |
| read_until_select.test | RUN | 1.201315 | 7.268353 | 5.420022 | 0.001392 | 0.001690 | 0.001578 |
| readable_pipe.test | LINK | 0.532397 | 2.939892 | 2.431733 | — | — | — |
| readable_pipe_select.test | LINK | 0.552974 | 3.105477 | 2.573769 | — | — | — |
| recycling_allocator.test | RUN | 0.151383 | 0.414921 | 0.473078 | 0.001270 | 0.001388 | 0.001225 |
| recycling_allocator_select.test | RUN | 0.146879 | 0.409137 | 0.475194 | 0.001082 | 0.001426 | 0.001125 |
| redirect_disposition.test | LINK | 0.704527 | 4.151579 | 3.666191 | — | — | — |
| redirect_disposition_select.test | LINK | 0.718916 | 4.109467 | 3.656424 | — | — | — |
| redirect_error.test | LINK | 0.639355 | 3.443475 | 3.215771 | — | — | — |
| redirect_error_select.test | LINK | 0.644291 | 3.422321 | 3.207283 | — | — | — |
| registered_buffer.test | LINK | 0.143838 | 0.334119 | 0.436294 | — | — | — |
| registered_buffer_select.test | LINK | 0.149868 | 0.341212 | 0.437069 | — | — | — |
| signal_set.test | RUN | 0.513973 | 2.903606 | 2.295663 | 0.001357 | 0.001344 | 0.001327 |
| signal_set_select.test | RUN | 0.539526 | 3.004640 | 2.509341 | 0.001276 | 0.001413 | 0.001481 |
| signal_set_base.test | LINK | 0.119135 | 0.269330 | 0.318505 | — | — | — |
| signal_set_base_select.test | LINK | 0.116199 | 0.270050 | 0.312752 | — | — | — |
| socket_base.test | RUN | 0.675211 | 4.229268 | 3.511663 | 0.001507 | 0.001429 | 0.001708 |
| socket_base_select.test | RUN | 0.687257 | 4.139777 | 3.485608 | 0.001277 | 0.001368 | 0.001388 |
| spawn.test | RUN | 1.125931 | 7.070158 | 6.079576 | 0.001570 | 0.001590 | 0.001658 |
| spawn_select.test | RUN | 1.133227 | 7.092868 | 6.011808 | 0.001628 | 0.001422 | 0.001677 |
| static_thread_pool.test | RUN | 0.282825 | 0.648823 | 0.780530 | 0.001234 | 0.001205 | 0.001471 |
| static_thread_pool_select.test | RUN | 0.288523 | 0.687404 | 0.977709 | 0.001193 | 0.001188 | 0.001342 |
| steady_timer.test | LINK | 0.312627 | 0.710119 | 1.106677 | — | — | — |
| steady_timer_select.test | LINK | 0.318521 | 0.740185 | 1.131516 | — | — | — |
| strand.test | RUN | 0.690551 | 3.991244 | 3.581031 | 0.001823 | 0.002087 | 0.002003 |
| strand_select.test | RUN | 0.719024 | 3.932702 | 3.545942 | 0.001554 | 0.001922 | 0.002094 |
| stream_file.test | LINK | 0.291808 | 0.627644 | 0.818432 | — | — | — |
| stream_file_select.test | LINK | 0.304110 | 0.627512 | 1.025143 | — | — | — |
| streambuf.test | RUN | 0.179619 | 0.369881 | 0.559304 | 0.001079 | 0.000985 | 0.000950 |
| streambuf_select.test | RUN | 0.179322 | 0.368835 | 0.565981 | 0.001186 | 0.000967 | 0.001258 |
| system_timer.test | LINK | 0.464039 | 2.535313 | 2.103563 | — | — | — |
| system_timer_select.test | LINK | 0.457378 | 2.501788 | 2.047002 | — | — | — |
| system_context.test | LINK | 0.192096 | 0.429814 | 0.483668 | — | — | — |
| system_context_select.test | LINK | 0.195743 | 0.460210 | 0.600325 | — | — | — |
| system_executor.test | LINK | 0.261195 | 1.441781 | 0.978338 | — | — | — |
| system_executor_select.test | LINK | 0.267701 | 1.408442 | 1.079440 | — | — | — |
| this_coro.test | LINK | 0.072299 | 0.161903 | 0.189684 | — | — | — |
| this_coro_select.test | LINK | 0.069813 | 0.161892 | 0.187350 | — | — | — |
| thread_pool.test | RUN | 0.311644 | 1.851912 | 1.273800 | 0.001644 | 0.001574 | 0.001651 |
| thread_pool_select.test | RUN | 0.321027 | 1.870519 | 1.376296 | 0.001502 | 0.001569 | 0.001623 |
| time_traits.test | LINK | 0.158107 | 0.366451 | 0.380611 | — | — | — |
| time_traits_select.test | LINK | 0.160778 | 0.395482 | 0.384512 | — | — | — |
| ts_buffer.test | LINK | 0.153129 | 0.565369 | 0.407938 | — | — | — |
| ts_buffer_select.test | LINK | 0.152745 | 0.564254 | 0.411421 | — | — | — |
| ts_executor.test | LINK | 0.214813 | 0.795471 | 0.639875 | — | — | — |
| ts_executor_select.test | LINK | 0.227143 | 0.829661 | 0.798273 | — | — | — |
| ts_internet.test | LINK | 0.237044 | 0.853909 | 1.137049 | — | — | — |
| ts_internet_select.test | LINK | 0.241007 | 0.883222 | 1.090744 | — | — | — |
| ts_io_context.test | LINK | 0.194391 | 0.657830 | 0.787758 | — | — | — |
| ts_io_context_select.test | LINK | 0.202102 | 0.695382 | 0.986548 | — | — | — |
| ts_net.test | LINK | 0.287091 | 1.025502 | 1.564898 | — | — | — |
| ts_net_select.test | LINK | 0.292863 | 1.050078 | 1.591822 | — | — | — |
| ts_netfwd.test | LINK | 0.286532 | 1.034812 | 1.568826 | — | — | — |
| ts_netfwd_select.test | LINK | 0.294308 | 1.057216 | 1.603557 | — | — | — |
| ts_socket.test | LINK | 0.241872 | 0.806289 | 1.202850 | — | — | — |
| ts_socket_select.test | LINK | 0.245511 | 0.819721 | 1.225770 | — | — | — |
| ts_timer.test | LINK | 0.209755 | 0.725542 | 1.058636 | — | — | — |
| ts_timer_select.test | LINK | 0.213586 | 0.741681 | 1.074161 | — | — | — |
| use_awaitable.test | LINK | 0.069881 | 0.240046 | 0.298204 | — | — | — |
| use_awaitable_select.test | LINK | 0.068446 | 0.237866 | 0.295563 | — | — | — |
| wait_traits.test | LINK | 0.066705 | 0.243207 | 0.299031 | — | — | — |
| wait_traits_select.test | LINK | 0.067874 | 0.226078 | 0.296501 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.067836 | 0.238894 | 0.295727 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.068958 | 0.241861 | 0.297588 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.068455 | 0.238478 | 0.300396 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.067138 | 0.240846 | 0.301428 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.066622 | 0.242477 | 0.291259 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.067675 | 0.242383 | 0.295944 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.070337 | 0.241106 | 0.297149 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.067577 | 0.238223 | 0.301630 | — | — | — |
| windows_object_handle.test | LINK | 0.193361 | 0.662309 | 0.786426 | — | — | — |
| windows_object_handle_select.test | LINK | 0.203325 | 0.705404 | 0.988032 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.201744 | 0.685202 | 0.865373 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.210924 | 0.736927 | 1.072496 | — | — | — |
| windows_random_access_handle.test | LINK | 0.196136 | 0.664583 | 0.781868 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.201288 | 0.700666 | 0.985816 | — | — | — |
| windows_stream_handle.test | LINK | 0.192263 | 0.652332 | 0.780427 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.204904 | 0.707616 | 0.984212 | — | — | — |
| writable_pipe.test | LINK | 0.374760 | 2.948045 | 2.481601 | — | — | — |
| writable_pipe_select.test | LINK | 0.382298 | 3.060357 | 2.624298 | — | — | — |
| write.test | RUN | 2.493673 | 15.042554 | 13.858867 | 0.001795 | 0.001679 | 0.001967 |
| write_select.test | RUN | 2.639993 | 15.101565 | 14.123489 | 0.001892 | 0.001868 | 0.001909 |
| write_at.test | RUN | 2.618372 | 19.944914 | 17.575345 | 0.002066 | 0.001903 | 0.001935 |
| write_at_select.test | RUN | 2.616831 | 19.950637 | 17.764421 | 0.002077 | 0.001827 | 0.002103 |
| any_executor.test | RUN | 0.891295 | 6.575407 | 5.845018 | 0.001555 | 0.001649 | 0.001773 |
| blocking.test | RUN | 1.512163 | 8.839008 | 11.657732 | 0.003142 | 0.003182 | 0.003255 |
| blocking_adaptation.test | RUN | 0.768826 | 3.765649 | 5.214552 | 0.001648 | 0.001877 | 0.001988 |
| context_as.test | RUN | 0.438759 | 2.599164 | 1.742026 | 0.001423 | 0.001596 | 0.001382 |
| executor.test | RUN | 0.104843 | 0.246077 | 0.309719 | 0.001080 | 0.001177 | 0.001202 |
| inline_exception_handling.test | RUN | 1.397743 | 8.322718 | 11.456986 | 0.002217 | 0.002340 | 0.003220 |
| invocable_archetype.test | RUN | 0.107461 | 0.240473 | 0.296734 | 0.001234 | 0.001372 | 0.001318 |
| mapping.test | RUN | 1.539315 | 7.921092 | 10.969725 | 0.002340 | 0.002326 | 0.002467 |
| outstanding_work.test | RUN | 0.696211 | 3.567670 | 4.953095 | 0.002086 | 0.002149 | 0.002234 |
| prefer_only.test | RUN | 0.246337 | 1.399488 | 1.095298 | 0.001276 | 0.001406 | 0.001153 |
| relationship.test | RUN | 0.582989 | 3.470149 | 4.743956 | 0.001410 | 0.002038 | 0.001570 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.004×, 0.997× | 1.001× |
| clang | 0.991× | 0.997×, 0.984× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001226s | 0.001190s | 0.001265s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001195s | 0.001223s | 0.001189s | byte equality observed |
| any_completion_handler.test | 10 | 0.001015s | 0.000999s | 0.001005s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001013s | 0.001014s | 0.000998s | byte equality observed |
| any_io_executor.test | 10 | 0.001202s | 0.001215s | 0.001193s | byte equality observed |
| any_io_executor_select.test | 6 | 0.001197s | 0.001183s | 0.001206s | byte equality observed |
| append.test | 7 | 0.000965s | 0.000947s | 0.000954s | byte equality observed |
| append_select.test | 10 | 0.000944s | 0.000943s | 0.000919s | byte equality observed |
| as_tuple.test | 6 | 0.001024s | 0.001008s | 0.001004s | byte equality observed |
| as_tuple_select.test | 10 | 0.000943s | 0.000942s | 0.000937s | byte equality observed |
| bind_allocator.test | 1 | 0.001458s | 0.001482s | 0.001527s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001193s | 0.001176s | 0.001173s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000898s | 0.000885s | 0.000891s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000795s | 0.000798s | 0.000795s | byte equality observed |
| bind_executor.test | 1 | 0.001506s | 0.001445s | 0.001521s | byte equality observed |
| bind_executor_select.test | 1 | 0.001730s | 0.001737s | 0.001742s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000877s | 0.000897s | 0.000888s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000842s | 0.000867s | 0.000852s | byte equality observed |
| buffer.test | 10 | 0.000814s | 0.000814s | 0.000835s | byte equality observed |
| buffer_select.test | 10 | 0.000809s | 0.000820s | 0.000820s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001013s | 0.001011s | 0.001012s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.000986s | 0.000953s | 0.000971s | byte equality observed |
| buffered_stream.test | 10 | 0.001003s | 0.000984s | 0.000993s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000999s | 0.000978s | 0.000964s | byte equality observed |
| buffered_write_stream.test | 10 | 0.000978s | 0.000988s | 0.000986s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000981s | 0.000963s | 0.000997s | byte equality observed |
| buffers_iterator.test | 10 | 0.000805s | 0.000812s | 0.000797s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000747s | 0.000730s | 0.000749s | byte equality observed |
| cancel_after.test | 1 | 0.003305s | 0.003256s | 0.003495s | byte equality observed |
| cancel_after_select.test | 1 | 0.002851s | 0.002707s | 0.002908s | byte equality observed |
| cancel_at.test | 1 | 0.003544s | 0.003475s | 0.003711s | byte equality observed |
| cancel_at_select.test | 1 | 0.003676s | 0.003470s | 0.003399s | byte equality observed |
| co_composed.test | 10 | 0.000827s | 0.000825s | 0.000821s | byte equality observed |
| co_composed_select.test | 10 | 0.000754s | 0.000747s | 0.000773s | byte equality observed |
| compose.test | 1 | 0.001582s | 0.001590s | 0.001563s | byte equality observed |
| compose_select.test | 1 | 0.001262s | 0.001194s | 0.001264s | byte equality observed |
| composed.test | 1 | 0.001829s | 0.001787s | 0.001821s | byte equality observed |
| composed_select.test | 1 | 0.001436s | 0.001428s | 0.001456s | byte equality observed |
| config.test | 10 | 0.000889s | 0.000894s | 0.000866s | byte equality observed |
| config_select.test | 10 | 0.000857s | 0.000863s | 0.000834s | byte equality observed |
| connect_pipe.test | 10 | 0.000870s | 0.000859s | 0.000876s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000839s | 0.000867s | 0.000851s | byte equality observed |
| consign.test | 10 | 0.000847s | 0.000831s | 0.000866s | byte equality observed |
| consign_select.test | 10 | 0.000791s | 0.000811s | 0.000801s | byte equality observed |
| deadline_timer.test | 1 | 0.002253s | 0.002155s | 0.002329s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001966s | 0.001967s | 0.002024s | byte equality observed |
| deferred.test | 10 | 0.000811s | 0.000818s | 0.000829s | byte equality observed |
| deferred_select.test | 10 | 0.000723s | 0.000735s | 0.000743s | byte equality observed |
| disposition.test | 10 | 0.000762s | 0.000766s | 0.000783s | byte equality observed |
| disposition_select.test | 10 | 0.000749s | 0.000768s | 0.000768s | byte equality observed |
| error.test | 10 | 0.000744s | 0.000757s | 0.000731s | byte equality observed |
| error_select.test | 10 | 0.000737s | 0.000757s | 0.000753s | byte equality observed |
| inline_executor.test | 10 | 0.000736s | 0.000743s | 0.000747s | byte equality observed |
| inline_executor_select.test | 10 | 0.000750s | 0.000752s | 0.000749s | byte equality observed |
| inline_or_executor.test | 10 | 0.000772s | 0.000764s | 0.000759s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000757s | 0.000763s | 0.000748s | byte equality observed |
| io_context.test | 1 | 0.001833s | 0.001840s | 0.001798s | byte equality observed |
| io_context_select.test | 1 | 0.002113s | 0.002105s | 0.002192s | byte equality observed |
| io_context_strand.test | 1 | 0.002087s | 0.002093s | 0.002133s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001807s | 0.001832s | 0.001824s | byte equality observed |
| ip_host_name.test | 10 | 0.000831s | 0.000831s | 0.000824s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000745s | 0.000748s | 0.000737s | byte equality observed |
| ip_icmp.test | 10 | 0.000763s | 0.000772s | 0.000749s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000768s | 0.000770s | 0.000751s | byte equality observed |
| ip_multicast.test | 10 | 0.000835s | 0.000842s | 0.000820s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000814s | 0.000811s | 0.000802s | byte equality observed |
| ip_tcp.test | 10 | 0.001033s | 0.001033s | 0.001020s | byte equality observed |
| ip_tcp_select.test | 10 | 0.000993s | 0.000998s | 0.000994s | byte equality observed |
| ip_udp.test | 10 | 0.000843s | 0.000841s | 0.000832s | byte equality observed |
| ip_udp_select.test | 10 | 0.000829s | 0.000837s | 0.000820s | byte equality observed |
| ip_unicast.test | 10 | 0.000803s | 0.000809s | 0.000796s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000801s | 0.000793s | 0.000786s | byte equality observed |
| ip_v6_only.test | 10 | 0.000808s | 0.000810s | 0.000799s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000796s | 0.000791s | 0.000794s | byte equality observed |
| is_read_buffered.test | 10 | 0.000740s | 0.000726s | 0.000725s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000744s | 0.000725s | 0.000726s | byte equality observed |
| is_write_buffered.test | 10 | 0.000742s | 0.000727s | 0.000710s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000734s | 0.000736s | 0.000733s | byte equality observed |
| prepend.test | 10 | 0.000794s | 0.000806s | 0.000788s | byte equality observed |
| prepend_select.test | 10 | 0.000776s | 0.000782s | 0.000758s | byte equality observed |
| read.test | 10 | 0.001120s | 0.001091s | 0.001065s | byte equality observed |
| read_at.test | 10 | 0.001325s | 0.001421s | 0.001301s | byte equality observed |
| read_at_select.test | 10 | 0.001330s | 0.001395s | 0.001293s | byte equality observed |
| read_select.test | 10 | 0.001113s | 0.001136s | 0.001048s | byte equality observed |
| read_until.test | 10 | 0.000937s | 0.000938s | 0.000870s | byte equality observed |
| read_until_select.test | 10 | 0.000954s | 0.000952s | 0.000869s | byte equality observed |
| recycling_allocator.test | 10 | 0.000795s | 0.000802s | 0.000734s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000782s | 0.000814s | 0.000747s | byte equality observed |
| signal_set.test | 10 | 0.000809s | 0.000807s | 0.000764s | byte equality observed |
| signal_set_select.test | 10 | 0.000806s | 0.000827s | 0.000810s | byte equality observed |
| socket_base.test | 10 | 0.000893s | 0.000877s | 0.000885s | byte equality observed |
| socket_base_select.test | 10 | 0.000893s | 0.000877s | 0.000896s | byte equality observed |
| spawn.test | 10 | 0.000958s | 0.000952s | 0.000945s | byte equality observed |
| spawn_select.test | 9 | 0.000971s | 0.000969s | 0.000958s | byte equality observed |
| static_thread_pool.test | 10 | 0.000788s | 0.000775s | 0.000816s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000770s | 0.000759s | 0.000789s | byte equality observed |
| strand.test | 1 | 0.001735s | 0.001704s | 0.001718s | byte equality observed |
| strand_select.test | 1 | 0.001451s | 0.001419s | 0.001501s | byte equality observed |
| streambuf.test | 10 | 0.000865s | 0.000890s | 0.000864s | byte equality observed |
| streambuf_select.test | 10 | 0.000837s | 0.000820s | 0.000821s | byte equality observed |
| thread_pool.test | 10 | 0.001534s | 0.001587s | 0.001560s | byte equality observed |
| thread_pool_select.test | 10 | 0.001545s | 0.001532s | 0.001501s | byte equality observed |
| write.test | 10 | 0.001205s | 0.001174s | 0.001190s | byte equality observed |
| write_at.test | 10 | 0.001323s | 0.001295s | 0.001285s | byte equality observed |
| write_at_select.test | 10 | 0.001291s | 0.001257s | 0.001256s | byte equality observed |
| write_select.test | 10 | 0.001195s | 0.001146s | 0.001132s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
