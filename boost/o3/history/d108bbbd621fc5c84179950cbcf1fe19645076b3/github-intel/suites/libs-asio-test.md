# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.800987 | 4.360499 | 3.742859 | 0.001908 | 0.002152 | 0.002263 |
| any_completion_executor_select.test | RUN | 0.819476 | 4.368610 | 3.905015 | 0.001914 | 0.002000 | 0.001819 |
| any_completion_handler.test | RUN | 0.776712 | 3.955265 | 3.393072 | 0.001621 | 0.001636 | 0.001650 |
| any_completion_handler_select.test | RUN | 0.795451 | 4.092417 | 3.631511 | 0.001526 | 0.001683 | 0.001527 |
| any_io_executor.test | RUN | 0.840235 | 4.683962 | 4.079272 | 0.002316 | 0.002057 | 0.002323 |
| any_io_executor_select.test | RUN | 0.862753 | 4.588480 | 4.159289 | 0.002092 | 0.002160 | 0.002079 |
| append.test | RUN | 0.665682 | 3.749811 | 3.020847 | 0.001303 | 0.001715 | 0.001458 |
| append_select.test | RUN | 0.684917 | 3.800739 | 3.005729 | 0.001504 | 0.001619 | 0.001481 |
| as_tuple.test | RUN | 0.865221 | 4.480359 | 4.188255 | 0.001487 | 0.001724 | 0.001572 |
| as_tuple_select.test | RUN | 0.870383 | 4.441046 | 4.133212 | 0.001517 | 0.001586 | 0.001414 |
| associated_allocator.test | LINK | 0.181736 | 0.373453 | 0.446655 | — | — | — |
| associated_allocator_select.test | LINK | 0.175078 | 0.376578 | 0.451962 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.191922 | 0.409018 | 0.486224 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.194679 | 0.405529 | 0.489064 | — | — | — |
| associated_executor.test | LINK | 0.271533 | 0.707895 | 0.785378 | — | — | — |
| associated_executor_select.test | LINK | 0.273502 | 0.701860 | 0.779880 | — | — | — |
| associated_immediate_executor.test | LINK | 0.252593 | 0.674098 | 0.700494 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.252938 | 0.664975 | 0.703249 | — | — | — |
| associator.test | LINK | 0.138811 | 0.315742 | 0.379195 | — | — | — |
| associator_select.test | LINK | 0.136637 | 0.309517 | 0.373226 | — | — | — |
| awaitable.test | LINK | 0.135959 | 0.313260 | 0.364867 | — | — | — |
| awaitable_select.test | LINK | 0.138200 | 0.312842 | 0.368880 | — | — | — |
| basic_datagram_socket.test | LINK | 0.439071 | 0.998453 | 1.400889 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.444515 | 1.027932 | 1.420340 | — | — | — |
| basic_deadline_timer.test | LINK | 0.522367 | 1.173822 | 1.621128 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.525587 | 1.206321 | 1.660671 | — | — | — |
| basic_file.test | LINK | 0.139594 | 0.311589 | 0.387754 | — | — | — |
| basic_file_select.test | LINK | 0.137632 | 0.317740 | 0.385458 | — | — | — |
| basic_random_access_file.test | LINK | 0.144163 | 0.298694 | 0.363034 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.144225 | 0.297452 | 0.361990 | — | — | — |
| basic_raw_socket.test | LINK | 0.441292 | 0.992935 | 1.382426 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.450334 | 1.018314 | 1.416256 | — | — | — |
| basic_readable_pipe.test | LINK | 0.422968 | 0.965340 | 1.198203 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.439068 | 1.010363 | 1.457781 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.428877 | 0.993690 | 1.382296 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.435779 | 1.011085 | 1.420516 | — | — | — |
| basic_signal_set.test | LINK | 0.405155 | 0.917234 | 1.072264 | — | — | — |
| basic_signal_set_select.test | LINK | 0.426385 | 0.970135 | 1.343198 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.436998 | 1.001516 | 1.418879 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.447425 | 1.028857 | 1.446245 | — | — | — |
| basic_stream_file.test | LINK | 0.140538 | 0.314703 | 0.375511 | — | — | — |
| basic_stream_file_select.test | LINK | 0.137111 | 0.316069 | 0.374009 | — | — | — |
| basic_stream_socket.test | LINK | 0.432846 | 0.977829 | 1.396709 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.446854 | 1.012026 | 1.436289 | — | — | — |
| basic_streambuf.test | LINK | 0.213824 | 0.461959 | 0.548403 | — | — | — |
| basic_streambuf_select.test | LINK | 0.216064 | 0.461937 | 0.547364 | — | — | — |
| basic_waitable_timer.test | LINK | 0.396080 | 0.941377 | 1.313622 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.403636 | 0.977301 | 1.344518 | — | — | — |
| basic_writable_pipe.test | LINK | 0.416106 | 0.950990 | 1.219669 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.430297 | 1.016555 | 1.490446 | — | — | — |
| bind_allocator.test | RUN | 0.729785 | 3.804629 | 3.329308 | 0.002032 | 0.001933 | 0.001822 |
| bind_allocator_select.test | RUN | 0.746976 | 3.887250 | 3.251884 | 0.001738 | 0.001599 | 0.001720 |
| bind_cancellation_slot.test | RUN | 0.750309 | 3.875021 | 3.338499 | 0.001188 | 0.001280 | 0.001212 |
| bind_cancellation_slot_select.test | RUN | 0.756925 | 3.898167 | 3.149869 | 0.001065 | 0.001268 | 0.001179 |
| bind_executor.test | RUN | 0.482653 | 2.540071 | 2.046562 | 0.001830 | 0.002127 | 0.001880 |
| bind_executor_select.test | RUN | 0.489113 | 2.559782 | 2.028631 | 0.001632 | 0.001676 | 0.001642 |
| bind_immediate_executor.test | RUN | 0.365149 | 2.067108 | 1.302789 | 0.001196 | 0.001136 | 0.001158 |
| bind_immediate_executor_select.test | RUN | 0.378962 | 2.028860 | 1.417067 | 0.001161 | 0.001188 | 0.001024 |
| buffer.test | RUN | 0.234952 | 0.853471 | 0.796871 | 0.001135 | 0.001151 | 0.001118 |
| buffer_select.test | RUN | 0.235764 | 0.848099 | 0.784503 | 0.001112 | 0.001098 | 0.001077 |
| buffer_registration.test | LINK | 0.166541 | 0.418646 | 0.453558 | — | — | — |
| buffer_registration_select.test | LINK | 0.166301 | 0.415580 | 0.449382 | — | — | — |
| buffered_read_stream.test | RUN | 0.834175 | 5.899438 | 5.016335 | 0.001502 | 0.001968 | 0.001883 |
| buffered_read_stream_select.test | RUN | 0.843026 | 6.090633 | 5.162063 | 0.001387 | 0.002020 | 0.001870 |
| buffered_stream.test | RUN | 1.504625 | 9.174794 | 8.444888 | 0.001815 | 0.001953 | 0.002116 |
| buffered_stream_select.test | RUN | 1.517674 | 9.207038 | 8.139137 | 0.001818 | 0.002048 | 0.001860 |
| buffered_write_stream.test | RUN | 1.521581 | 7.933021 | 7.212417 | 0.001930 | 0.001827 | 0.001936 |
| buffered_write_stream_select.test | RUN | 1.520429 | 8.064789 | 6.937488 | 0.001791 | 0.002002 | 0.001934 |
| buffers_iterator.test | RUN | 0.386083 | 0.726620 | 1.144015 | 0.001385 | 0.001493 | 0.001383 |
| buffers_iterator_select.test | RUN | 0.383106 | 0.722418 | 1.140882 | 0.001403 | 0.001497 | 0.001446 |
| cancel_after.test | RUN | 1.177540 | 6.211451 | 5.269252 | 0.003623 | 0.003837 | 0.003568 |
| cancel_after_select.test | RUN | 1.178608 | 6.131891 | 5.262363 | 0.003082 | 0.003725 | 0.003472 |
| cancel_at.test | RUN | 1.167318 | 5.325195 | 4.918815 | 0.003014 | 0.003315 | 0.003122 |
| cancel_at_select.test | RUN | 1.184714 | 5.158526 | 4.854338 | 0.002995 | 0.003174 | 0.002715 |
| cancellation_signal.test | LINK | 0.156379 | 0.252711 | 0.290483 | — | — | — |
| cancellation_signal_select.test | LINK | 0.178809 | 0.244629 | 0.287322 | — | — | — |
| cancellation_state.test | LINK | 0.178334 | 0.250180 | 0.295158 | — | — | — |
| cancellation_state_select.test | LINK | 0.176889 | 0.250756 | 0.293346 | — | — | — |
| cancellation_type.test | LINK | 0.140913 | 0.211714 | 0.387966 | — | — | — |
| cancellation_type_select.test | LINK | 0.142166 | 0.195430 | 0.388649 | — | — | — |
| co_composed.test | RUN | 0.139082 | 0.209851 | 0.372679 | 0.001428 | 0.001144 | 0.001265 |
| co_composed_select.test | RUN | 0.142047 | 0.206656 | 0.384708 | 0.001346 | 0.001129 | 0.001180 |
| co_spawn.test | LINK | 0.141887 | 0.201227 | 0.376274 | — | — | — |
| co_spawn_select.test | LINK | 0.147006 | 0.225393 | 0.371664 | — | — | — |
| completion_condition.test | LINK | 0.186294 | 0.466582 | 0.499104 | — | — | — |
| completion_condition_select.test | LINK | 0.191012 | 0.467908 | 0.494479 | — | — | — |
| compose.test | RUN | 0.932873 | 4.785861 | 4.151701 | 0.002054 | 0.002145 | 0.001870 |
| compose_select.test | RUN | 0.933831 | 4.756398 | 4.130801 | 0.001982 | 0.001714 | 0.001534 |
| composed.test | RUN | 0.914316 | 4.698854 | 4.134290 | 0.001606 | 0.001766 | 0.001592 |
| composed_select.test | RUN | 0.931936 | 4.636759 | 4.106880 | 0.001606 | 0.001803 | 0.001364 |
| config.test | RUN | 0.492824 | 3.072503 | 1.935473 | 0.001782 | 0.001725 | 0.001486 |
| config_select.test | RUN | 0.554813 | 3.197333 | 2.142838 | 0.001650 | 0.001674 | 0.001417 |
| connect.test | LINK | 1.632771 | 10.154743 | 8.607426 | — | — | — |
| connect_select.test | LINK | 1.684435 | 10.116675 | 8.667512 | — | — | — |
| connect_pipe.test | RUN | 0.770961 | 3.908938 | 3.247539 | 0.001606 | 0.001714 | 0.001532 |
| connect_pipe_select.test | RUN | 0.804782 | 4.017303 | 3.499300 | 0.001584 | 0.001736 | 0.001580 |
| consign.test | RUN | 0.672114 | 3.824447 | 3.028863 | 0.001624 | 0.001631 | 0.001634 |
| consign_select.test | RUN | 0.681920 | 3.882318 | 3.018142 | 0.001652 | 0.001506 | 0.001256 |
| coroutine.test | LINK | 0.152389 | 0.372725 | 0.424483 | — | — | — |
| coroutine_select.test | LINK | 0.152154 | 0.374952 | 0.420318 | — | — | — |
| deadline_timer.test | RUN | 1.003027 | 4.913593 | 4.243116 | 0.002964 | 0.003188 | 0.003142 |
| deadline_timer_select.test | RUN | 1.015067 | 4.834475 | 4.291352 | 0.002955 | 0.002846 | 0.002749 |
| deferred.test | RUN | 0.153042 | 0.342761 | 0.395620 | 0.001378 | 0.001534 | 0.001305 |
| deferred_select.test | RUN | 0.155842 | 0.342048 | 0.408313 | 0.001896 | 0.001634 | 0.001271 |
| detached.test | LINK | 0.179219 | 0.374103 | 0.446104 | — | — | — |
| detached_select.test | LINK | 0.178590 | 0.373999 | 0.442618 | — | — | — |
| disposition.test | RUN | 0.228673 | 0.908723 | 0.850801 | 0.001091 | 0.001638 | 0.001606 |
| disposition_select.test | RUN | 0.164872 | 0.903242 | 0.848534 | 0.001189 | 0.001668 | 0.001450 |
| error.test | RUN | 0.150602 | 0.869112 | 0.751057 | 0.001187 | 0.001523 | 0.001396 |
| error_select.test | RUN | 0.151344 | 0.852701 | 0.772444 | 0.001151 | 0.001638 | 0.001291 |
| file_base.test | LINK | 0.186821 | 0.720866 | 0.711036 | — | — | — |
| file_base_select.test | LINK | 0.180626 | 0.719036 | 0.816886 | — | — | — |
| fwd_first.test | LINK | 0.418867 | 1.164830 | 1.497873 | — | — | — |
| fwd_last.test | LINK | 0.414946 | 0.990103 | 1.459698 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.157581 | 0.398665 | 0.518921 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.153205 | 0.399475 | 0.510020 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.708504 | 3.756027 | 3.018675 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.703317 | 3.854909 | 3.009100 | — | — | — |
| generic_raw_protocol.test | LINK | 0.720356 | 3.781387 | 3.035184 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.711420 | 3.861170 | 3.039961 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.615288 | 3.127415 | 2.590329 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.607654 | 3.154797 | 2.577157 | — | — | — |
| generic_stream_protocol.test | LINK | 0.663199 | 3.430738 | 2.791520 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.661985 | 3.477909 | 2.756312 | — | — | — |
| high_resolution_timer.test | LINK | 0.266216 | 0.602983 | 0.800992 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.271572 | 0.614854 | 0.805954 | — | — | — |
| immediate.test | LINK | 0.184649 | 0.462267 | 0.499622 | — | — | — |
| immediate_select.test | LINK | 0.177283 | 0.449417 | 0.498976 | — | — | — |
| inline_executor.test | RUN | 0.221691 | 0.707892 | 0.741076 | 0.001056 | 0.001216 | 0.001042 |
| inline_executor_select.test | RUN | 0.223232 | 0.718814 | 0.745348 | 0.001146 | 0.001176 | 0.001091 |
| inline_or_executor.test | RUN | 0.391373 | 2.215900 | 1.481295 | 0.001149 | 0.001142 | 0.001098 |
| inline_or_executor_select.test | RUN | 0.397659 | 2.241982 | 1.624418 | 0.001086 | 0.001260 | 0.001053 |
| io_context.test | RUN | 0.570980 | 3.403970 | 2.603611 | 0.002063 | 0.002243 | 0.002675 |
| io_context_select.test | RUN | 0.575126 | 3.337191 | 2.596383 | 0.001769 | 0.002012 | 0.002052 |
| io_context_strand.test | RUN | 0.518352 | 3.145032 | 2.306534 | 0.002065 | 0.002576 | 0.002145 |
| io_context_strand_select.test | RUN | 0.526364 | 3.246348 | 2.277631 | 0.001837 | 0.002574 | 0.001893 |
| ip_address.test | LINK | 0.188629 | 1.016939 | 0.639310 | — | — | — |
| ip_address_select.test | LINK | 0.185846 | 0.919948 | 0.646453 | — | — | — |
| ip_address_v4.test | LINK | 0.196239 | 0.738866 | 0.704729 | — | — | — |
| ip_address_v4_select.test | LINK | 0.192554 | 0.710326 | 0.704329 | — | — | — |
| ip_address_v6.test | LINK | 0.248482 | 0.893121 | 0.843378 | — | — | — |
| ip_address_v6_select.test | LINK | 0.246288 | 0.900483 | 0.849083 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.164511 | 0.433026 | 0.545362 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.161037 | 0.436846 | 0.573475 | — | — | — |
| ip_basic_resolver.test | LINK | 0.265081 | 0.621010 | 0.835638 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.270255 | 0.633148 | 0.856037 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.091293 | 0.204684 | 0.230800 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.087208 | 0.205883 | 0.238611 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.161826 | 0.457428 | 0.548962 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.158683 | 0.456578 | 0.702828 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.157061 | 0.405631 | 0.858697 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.153213 | 0.393767 | 0.869424 | — | — | — |
| ip_host_name.test | RUN | 0.171171 | 0.551291 | 0.984101 | 0.001163 | 0.001131 | 0.001552 |
| ip_host_name_select.test | RUN | 0.165591 | 0.557752 | 0.984540 | 0.001078 | 0.001182 | 0.001513 |
| ip_icmp.test | RUN | 0.877359 | 6.805879 | 6.471154 | 0.001046 | 0.001587 | 0.001368 |
| ip_icmp_select.test | RUN | 0.880508 | 7.372478 | 6.332172 | 0.001055 | 0.001684 | 0.001505 |
| ip_multicast.test | RUN | 0.509171 | 4.184015 | 3.622593 | 0.001304 | 0.001903 | 0.001656 |
| ip_multicast_select.test | RUN | 0.529103 | 4.125237 | 3.567072 | 0.001198 | 0.001758 | 0.001648 |
| ip_resolver_query_base.test | LINK | 0.100417 | 0.362088 | 0.406530 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.106460 | 0.346157 | 0.409140 | — | — | — |
| ip_tcp.test | RUN | 1.339819 | 12.311114 | 9.811042 | 0.001528 | 0.002392 | 0.001966 |
| ip_tcp_select.test | RUN | 1.349362 | 12.825657 | 9.513047 | 0.001568 | 0.001896 | 0.002032 |
| ip_udp.test | RUN | 0.952484 | 8.691401 | 6.783885 | 0.001368 | 0.001934 | 0.001612 |
| ip_udp_select.test | RUN | 0.954282 | 8.997833 | 6.594588 | 0.001213 | 0.001869 | 0.001676 |
| ip_unicast.test | RUN | 0.460871 | 3.780520 | 3.124686 | 0.001254 | 0.001616 | 0.001552 |
| ip_unicast_select.test | RUN | 0.464596 | 3.821998 | 3.091686 | 0.001130 | 0.001755 | 0.001379 |
| ip_v6_only.test | RUN | 0.470089 | 3.904941 | 3.209828 | 0.001206 | 0.001700 | 0.001660 |
| ip_v6_only_select.test | RUN | 0.482128 | 4.007016 | 3.161730 | 0.001215 | 0.001717 | 0.001520 |
| is_read_buffered.test | RUN | 0.313967 | 1.158011 | 1.676342 | 0.001170 | 0.001608 | 0.001516 |
| is_read_buffered_select.test | RUN | 0.316089 | 1.202135 | 1.689515 | 0.001050 | 0.001598 | 0.001354 |
| is_write_buffered.test | RUN | 0.309735 | 1.167604 | 1.656789 | 0.001128 | 0.001596 | 0.001454 |
| is_write_buffered_select.test | RUN | 0.310318 | 1.199002 | 1.701000 | 0.001104 | 0.001525 | 0.001424 |
| local_basic_endpoint.test | LINK | 0.159626 | 0.662832 | 0.880871 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.155587 | 0.653829 | 0.882902 | — | — | — |
| local_connect_pair.test | LINK | 0.466306 | 3.849576 | 2.983748 | — | — | — |
| local_connect_pair_select.test | LINK | 0.509887 | 3.802827 | 2.949840 | — | — | — |
| local_datagram_protocol.test | LINK | 0.918892 | 5.055201 | 4.160929 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.941817 | 5.074199 | 4.060713 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.948525 | 4.898754 | 4.127288 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.929416 | 4.947341 | 4.113752 | — | — | — |
| local_stream_protocol.test | LINK | 0.853936 | 4.677352 | 3.943251 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.876562 | 4.693305 | 3.883601 | — | — | — |
| placeholders.test | LINK | 0.156846 | 0.351214 | 0.420202 | — | — | — |
| placeholders_select.test | LINK | 0.160960 | 0.359197 | 0.419110 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.423032 | 0.962555 | 1.263387 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.430060 | 1.014991 | 1.521929 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.413226 | 0.960983 | 1.234506 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.431755 | 1.014981 | 1.487777 | — | — | — |
| posix_descriptor_base.test | LINK | 0.168310 | 0.372833 | 0.419167 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.170260 | 0.367207 | 0.404582 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.878626 | 4.649645 | 3.946929 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.894825 | 4.749915 | 4.023840 | — | — | — |
| prepend.test | RUN | 0.665298 | 3.826893 | 3.117530 | 0.001673 | 0.001650 | 0.001494 |
| prepend_select.test | RUN | 0.680345 | 3.904214 | 3.095806 | 0.001404 | 0.001600 | 0.001498 |
| random_access_file.test | LINK | 0.382715 | 0.871656 | 1.008112 | — | — | — |
| random_access_file_select.test | LINK | 0.396375 | 0.925046 | 1.256808 | — | — | — |
| read.test | RUN | 3.530026 | 22.787529 | 17.857231 | 0.002360 | 0.002120 | 0.002320 |
| read_select.test | RUN | 3.538688 | 22.587701 | 18.003114 | 0.002144 | 0.002150 | 0.002128 |
| read_at.test | RUN | 3.368683 | 29.093175 | 23.469968 | 0.002764 | 0.002932 | 0.002160 |
| read_at_select.test | RUN | 3.380847 | 29.072725 | 23.577188 | 0.002676 | 0.002777 | 0.002442 |
| read_until.test | RUN | 1.538347 | 8.897683 | 6.774921 | 0.001348 | 0.001939 | 0.001486 |
| read_until_select.test | RUN | 1.551642 | 9.031251 | 6.982687 | 0.001669 | 0.001705 | 0.001499 |
| readable_pipe.test | LINK | 0.703785 | 3.722132 | 3.011407 | — | — | — |
| readable_pipe_select.test | LINK | 0.723573 | 3.907911 | 3.200978 | — | — | — |
| recycling_allocator.test | RUN | 0.201567 | 0.522318 | 0.570233 | 0.001567 | 0.001580 | 0.001392 |
| recycling_allocator_select.test | RUN | 0.200577 | 0.533340 | 0.593699 | 0.001385 | 0.001570 | 0.001424 |
| redirect_disposition.test | LINK | 0.934414 | 5.257918 | 4.671501 | — | — | — |
| redirect_disposition_select.test | LINK | 0.940848 | 5.208148 | 4.646417 | — | — | — |
| redirect_error.test | LINK | 0.834774 | 4.384230 | 4.065245 | — | — | — |
| redirect_error_select.test | LINK | 0.849052 | 4.338215 | 4.031903 | — | — | — |
| registered_buffer.test | LINK | 0.202065 | 0.439770 | 0.539438 | — | — | — |
| registered_buffer_select.test | LINK | 0.198311 | 0.431218 | 0.547550 | — | — | — |
| signal_set.test | RUN | 0.680657 | 3.653973 | 2.893348 | 0.001504 | 0.001636 | 0.001443 |
| signal_set_select.test | RUN | 0.699422 | 3.798408 | 3.175965 | 0.001370 | 0.001503 | 0.001550 |
| signal_set_base.test | LINK | 0.157570 | 0.347757 | 0.386619 | — | — | — |
| signal_set_base_select.test | LINK | 0.156154 | 0.348579 | 0.389666 | — | — | — |
| socket_base.test | RUN | 0.902106 | 5.325684 | 4.273456 | 0.001494 | 0.001754 | 0.001708 |
| socket_base_select.test | RUN | 0.897244 | 5.174071 | 4.232701 | 0.001541 | 0.001640 | 0.001576 |
| spawn.test | RUN | 1.449981 | 8.980252 | 7.456116 | 0.001918 | 0.002038 | 0.001658 |
| spawn_select.test | RUN | 1.472791 | 8.959978 | 7.419563 | 0.001867 | 0.001876 | 0.001664 |
| static_thread_pool.test | RUN | 0.370791 | 0.848173 | 0.979986 | 0.001512 | 0.001459 | 0.001409 |
| static_thread_pool_select.test | RUN | 0.381648 | 0.912366 | 1.257083 | 0.001466 | 0.001430 | 0.001383 |
| steady_timer.test | LINK | 0.414246 | 0.936014 | 1.345241 | — | — | — |
| steady_timer_select.test | LINK | 0.422385 | 0.975122 | 1.379866 | — | — | — |
| strand.test | RUN | 0.955148 | 5.079512 | 4.443900 | 0.002234 | 0.002499 | 0.002044 |
| strand_select.test | RUN | 0.973028 | 5.038787 | 4.431570 | 0.001883 | 0.001869 | 0.002300 |
| stream_file.test | LINK | 0.401106 | 0.872781 | 1.034867 | — | — | — |
| stream_file_select.test | LINK | 0.414844 | 0.826124 | 1.252729 | — | — | — |
| streambuf.test | RUN | 0.227612 | 0.463345 | 0.705484 | 0.001091 | 0.001119 | 0.001436 |
| streambuf_select.test | RUN | 0.221066 | 0.461840 | 0.582926 | 0.001017 | 0.001097 | 0.001004 |
| system_timer.test | LINK | 0.557118 | 3.127985 | 2.599715 | — | — | — |
| system_timer_select.test | LINK | 0.565089 | 3.089684 | 2.566778 | — | — | — |
| system_context.test | LINK | 0.235346 | 0.513098 | 0.598491 | — | — | — |
| system_context_select.test | LINK | 0.245534 | 0.554232 | 0.752075 | — | — | — |
| system_executor.test | LINK | 0.334720 | 1.791605 | 1.204553 | — | — | — |
| system_executor_select.test | LINK | 0.346498 | 1.763554 | 1.348513 | — | — | — |
| this_coro.test | LINK | 0.088422 | 0.199652 | 0.237506 | — | — | — |
| this_coro_select.test | LINK | 0.088368 | 0.203393 | 0.230046 | — | — | — |
| thread_pool.test | RUN | 0.393766 | 2.932819 | 1.586528 | 0.002336 | 0.003135 | 0.002174 |
| thread_pool_select.test | RUN | 0.404536 | 3.088114 | 1.732692 | 0.002080 | 0.002603 | 0.002263 |
| time_traits.test | LINK | 0.197052 | 0.656733 | 0.474555 | — | — | — |
| time_traits_select.test | LINK | 0.200930 | 0.652996 | 0.559138 | — | — | — |
| ts_buffer.test | LINK | 0.195981 | 0.729518 | 0.641407 | — | — | — |
| ts_buffer_select.test | LINK | 0.193461 | 0.729757 | 0.814062 | — | — | — |
| ts_executor.test | LINK | 0.279174 | 1.010464 | 1.347234 | — | — | — |
| ts_executor_select.test | LINK | 0.291581 | 1.071469 | 1.628015 | — | — | — |
| ts_internet.test | LINK | 0.300102 | 1.118101 | 1.637449 | — | — | — |
| ts_internet_select.test | LINK | 0.309810 | 1.141398 | 1.663641 | — | — | — |
| ts_io_context.test | LINK | 0.244897 | 0.846027 | 1.020564 | — | — | — |
| ts_io_context_select.test | LINK | 0.256913 | 0.895159 | 1.278430 | — | — | — |
| ts_net.test | LINK | 0.355940 | 1.327324 | 2.001346 | — | — | — |
| ts_net_select.test | LINK | 0.365717 | 1.337106 | 2.041806 | — | — | — |
| ts_netfwd.test | LINK | 0.361971 | 1.306222 | 2.024856 | — | — | — |
| ts_netfwd_select.test | LINK | 0.365426 | 1.341417 | 2.060891 | — | — | — |
| ts_socket.test | LINK | 0.297951 | 1.050117 | 1.560103 | — | — | — |
| ts_socket_select.test | LINK | 0.301559 | 1.062780 | 1.566513 | — | — | — |
| ts_timer.test | LINK | 0.263688 | 0.935495 | 1.339735 | — | — | — |
| ts_timer_select.test | LINK | 0.268371 | 0.948402 | 1.375609 | — | — | — |
| use_awaitable.test | LINK | 0.091294 | 0.315481 | 0.383474 | — | — | — |
| use_awaitable_select.test | LINK | 0.088750 | 0.312986 | 0.387305 | — | — | — |
| wait_traits.test | LINK | 0.087234 | 0.316405 | 0.380941 | — | — | — |
| wait_traits_select.test | LINK | 0.088305 | 0.310035 | 0.373937 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.092733 | 0.315453 | 0.383038 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.089779 | 0.312180 | 0.382489 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.090351 | 0.311468 | 0.382320 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.088677 | 0.312945 | 0.379886 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.087988 | 0.318045 | 0.374314 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.091369 | 0.316043 | 0.375360 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.088309 | 0.316630 | 0.374924 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.088958 | 0.310441 | 0.386059 | — | — | — |
| windows_object_handle.test | LINK | 0.242052 | 0.854927 | 1.009376 | — | — | — |
| windows_object_handle_select.test | LINK | 0.270001 | 0.909216 | 1.273174 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.396992 | 0.897106 | 1.110110 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.413596 | 0.968662 | 1.387013 | — | — | — |
| windows_random_access_handle.test | LINK | 0.381835 | 0.871901 | 1.018290 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.396873 | 0.908961 | 1.275533 | — | — | — |
| windows_stream_handle.test | LINK | 0.375110 | 0.865386 | 1.018102 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.397560 | 0.922411 | 1.303740 | — | — | — |
| writable_pipe.test | LINK | 0.707628 | 3.777670 | 3.277963 | — | — | — |
| writable_pipe_select.test | LINK | 0.747292 | 3.919419 | 3.412391 | — | — | — |
| write.test | RUN | 3.467358 | 18.919420 | 17.828933 | 0.002320 | 0.002179 | 0.002106 |
| write_select.test | RUN | 3.457308 | 18.901094 | 17.959802 | 0.002170 | 0.002136 | 0.002128 |
| write_at.test | RUN | 3.313507 | 24.906254 | 22.725075 | 0.002447 | 0.002418 | 0.002361 |
| write_at_select.test | RUN | 3.367698 | 24.548827 | 22.526718 | 0.002358 | 0.002134 | 0.002455 |
| any_executor.test | RUN | 1.134373 | 8.329665 | 7.225945 | 0.002393 | 0.002211 | 0.002455 |
| blocking.test | RUN | 2.012066 | 11.154859 | 15.151988 | 0.004751 | 0.004831 | 0.004748 |
| blocking_adaptation.test | RUN | 1.010955 | 4.808783 | 6.817354 | 0.002761 | 0.002871 | 0.002900 |
| context_as.test | RUN | 0.583484 | 3.371816 | 2.292185 | 0.001793 | 0.001564 | 0.001607 |
| executor.test | RUN | 0.145825 | 0.322358 | 0.408398 | 0.001472 | 0.001699 | 0.001504 |
| inline_exception_handling.test | RUN | 2.063150 | 10.542233 | 15.190905 | 0.002761 | 0.003079 | 0.003171 |
| invocable_archetype.test | RUN | 0.141858 | 0.330149 | 0.410016 | 0.001368 | 0.001490 | 0.001461 |
| mapping.test | RUN | 2.013029 | 10.357088 | 15.196997 | 0.002883 | 0.003837 | 0.003310 |
| outstanding_work.test | RUN | 0.914816 | 4.704544 | 6.643066 | 0.002691 | 0.002796 | 0.003171 |
| prefer_only.test | RUN | 0.326883 | 1.818051 | 1.468139 | 0.001407 | 0.001500 | 0.001516 |
| relationship.test | RUN | 0.589417 | 3.984211 | 5.813326 | 0.002616 | 0.001930 | 0.002032 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.021× | 1.001×, 1.040× | 0.979× |
| clang | 1.002× | 1.003×, 1.001× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 2 | 0.001614s | 0.001642s | 0.001616s | byte equality observed |
| any_completion_executor_select.test | 5 | 0.001598s | 0.001608s | 0.001602s | byte equality observed |
| any_completion_handler.test | 9 | 0.001274s | 0.001314s | 0.001235s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001266s | 0.001334s | 0.001282s | byte equality observed |
| any_io_executor.test | 6 | 0.001542s | 0.001606s | 0.001551s | byte equality observed |
| any_io_executor_select.test | 7 | 0.001577s | 0.001588s | 0.001578s | byte equality observed |
| append.test | 10 | 0.001222s | 0.001222s | 0.001241s | byte equality observed |
| append_select.test | 10 | 0.001220s | 0.001224s | 0.001170s | byte equality observed |
| as_tuple.test | 8 | 0.001289s | 0.001283s | 0.001304s | byte equality observed |
| as_tuple_select.test | 10 | 0.001206s | 0.001207s | 0.001239s | byte equality observed |
| bind_allocator.test | 1 | 0.001641s | 0.001612s | 0.001693s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001417s | 0.001312s | 0.001416s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001094s | 0.001086s | 0.001109s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001009s | 0.000990s | 0.001028s | byte equality observed |
| bind_executor.test | 1 | 0.001622s | 0.001647s | 0.001716s | byte equality observed |
| bind_executor_select.test | 1 | 0.001818s | 0.001847s | 0.001808s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001054s | 0.001055s | 0.001053s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001081s | 0.001108s | 0.001048s | byte equality observed |
| buffer.test | 10 | 0.001044s | 0.001080s | 0.001072s | byte equality observed |
| buffer_select.test | 10 | 0.001048s | 0.001006s | 0.001051s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001316s | 0.001308s | 0.001278s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001278s | 0.001250s | 0.001312s | byte equality observed |
| buffered_stream.test | 10 | 0.001274s | 0.001292s | 0.001275s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001261s | 0.001231s | 0.001252s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001258s | 0.001229s | 0.001305s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001280s | 0.001234s | 0.001229s | byte equality observed |
| buffers_iterator.test | 10 | 0.001032s | 0.000995s | 0.000996s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000956s | 0.000933s | 0.000914s | byte equality observed |
| cancel_after.test | 1 | 0.003065s | 0.003325s | 0.003235s | byte equality observed |
| cancel_after_select.test | 1 | 0.002680s | 0.002785s | 0.002640s | byte equality observed |
| cancel_at.test | 1 | 0.003057s | 0.003282s | 0.003318s | byte equality observed |
| cancel_at_select.test | 1 | 0.003086s | 0.003397s | 0.003506s | byte equality observed |
| co_composed.test | 10 | 0.000996s | 0.001007s | 0.001006s | byte equality observed |
| co_composed_select.test | 10 | 0.000957s | 0.000985s | 0.000892s | byte equality observed |
| compose.test | 1 | 0.001645s | 0.001763s | 0.001625s | byte equality observed |
| compose_select.test | 1 | 0.001391s | 0.001377s | 0.001338s | byte equality observed |
| composed.test | 1 | 0.001790s | 0.001927s | 0.001846s | byte equality observed |
| composed_select.test | 1 | 0.001501s | 0.001664s | 0.001610s | byte equality observed |
| config.test | 10 | 0.001071s | 0.001135s | 0.001101s | byte equality observed |
| config_select.test | 10 | 0.001089s | 0.001163s | 0.001090s | byte equality observed |
| connect_pipe.test | 10 | 0.001114s | 0.001158s | 0.001118s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001097s | 0.001119s | 0.001084s | byte equality observed |
| consign.test | 10 | 0.001077s | 0.001132s | 0.001079s | byte equality observed |
| consign_select.test | 10 | 0.001005s | 0.001045s | 0.000989s | byte equality observed |
| deadline_timer.test | 1 | 0.002273s | 0.002289s | 0.002234s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002067s | 0.002106s | 0.002127s | byte equality observed |
| deferred.test | 10 | 0.000982s | 0.000997s | 0.001008s | byte equality observed |
| deferred_select.test | 10 | 0.000907s | 0.000923s | 0.000924s | byte equality observed |
| disposition.test | 10 | 0.000979s | 0.000965s | 0.000997s | byte equality observed |
| disposition_select.test | 10 | 0.000967s | 0.000989s | 0.000983s | byte equality observed |
| error.test | 10 | 0.000951s | 0.000956s | 0.000936s | byte equality observed |
| error_select.test | 10 | 0.000939s | 0.000974s | 0.000945s | byte equality observed |
| inline_executor.test | 10 | 0.000933s | 0.000964s | 0.000958s | byte equality observed |
| inline_executor_select.test | 10 | 0.000957s | 0.000978s | 0.000948s | byte equality observed |
| inline_or_executor.test | 10 | 0.000946s | 0.000996s | 0.000955s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000957s | 0.000999s | 0.000954s | byte equality observed |
| io_context.test | 1 | 0.001874s | 0.001892s | 0.002033s | byte equality observed |
| io_context_select.test | 1 | 0.002115s | 0.002177s | 0.002251s | byte equality observed |
| io_context_strand.test | 1 | 0.002134s | 0.002193s | 0.002283s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001928s | 0.001883s | 0.002017s | byte equality observed |
| ip_host_name.test | 10 | 0.001006s | 0.001012s | 0.000992s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000944s | 0.000965s | 0.000916s | byte equality observed |
| ip_icmp.test | 10 | 0.000975s | 0.000999s | 0.000935s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000954s | 0.000977s | 0.000921s | byte equality observed |
| ip_multicast.test | 10 | 0.001042s | 0.001061s | 0.001049s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001028s | 0.001011s | 0.001038s | byte equality observed |
| ip_tcp.test | 10 | 0.001316s | 0.001331s | 0.001343s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001265s | 0.001266s | 0.001256s | byte equality observed |
| ip_udp.test | 10 | 0.001054s | 0.001059s | 0.001033s | byte equality observed |
| ip_udp_select.test | 10 | 0.001060s | 0.001049s | 0.001032s | byte equality observed |
| ip_unicast.test | 10 | 0.001029s | 0.000999s | 0.000996s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001009s | 0.001001s | 0.000991s | byte equality observed |
| ip_v6_only.test | 10 | 0.001010s | 0.001004s | 0.001005s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001000s | 0.001023s | 0.000989s | byte equality observed |
| is_read_buffered.test | 10 | 0.000935s | 0.000956s | 0.000929s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000931s | 0.000960s | 0.000922s | byte equality observed |
| is_write_buffered.test | 10 | 0.000933s | 0.001018s | 0.000921s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000957s | 0.001099s | 0.000938s | byte equality observed |
| prepend.test | 10 | 0.001022s | 0.001081s | 0.001000s | byte equality observed |
| prepend_select.test | 10 | 0.001012s | 0.001119s | 0.001000s | byte equality observed |
| read.test | 10 | 0.001486s | 0.001465s | 0.001364s | byte equality observed |
| read_at.test | 10 | 0.001852s | 0.002045s | 0.001723s | byte equality observed |
| read_at_select.test | 10 | 0.001874s | 0.001994s | 0.001810s | byte equality observed |
| read_select.test | 10 | 0.001505s | 0.001435s | 0.001440s | byte equality observed |
| read_until.test | 10 | 0.001225s | 0.001259s | 0.001201s | byte equality observed |
| read_until_select.test | 10 | 0.001246s | 0.001207s | 0.001175s | byte equality observed |
| recycling_allocator.test | 10 | 0.001010s | 0.001000s | 0.001009s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001014s | 0.001040s | 0.001008s | byte equality observed |
| signal_set.test | 10 | 0.001038s | 0.001040s | 0.001030s | byte equality observed |
| signal_set_select.test | 10 | 0.001014s | 0.001020s | 0.001020s | byte equality observed |
| socket_base.test | 10 | 0.001101s | 0.001143s | 0.001116s | byte equality observed |
| socket_base_select.test | 10 | 0.001079s | 0.001106s | 0.001093s | byte equality observed |
| spawn.test | 10 | 0.001233s | 0.001252s | 0.001238s | byte equality observed |
| spawn_select.test | 10 | 0.001201s | 0.001242s | 0.001182s | byte equality observed |
| static_thread_pool.test | 10 | 0.000976s | 0.001009s | 0.000997s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000971s | 0.001004s | 0.000976s | byte equality observed |
| strand.test | 1 | 0.001930s | 0.001907s | 0.001997s | byte equality observed |
| strand_select.test | 1 | 0.001646s | 0.001699s | 0.001729s | byte equality observed |
| streambuf.test | 10 | 0.001073s | 0.001078s | 0.001078s | byte equality observed |
| streambuf_select.test | 10 | 0.001047s | 0.001071s | 0.001090s | byte equality observed |
| thread_pool.test | 9 | 0.002344s | 0.002329s | 0.002365s | byte equality observed |
| thread_pool_select.test | 9 | 0.002301s | 0.002316s | 0.002339s | byte equality observed |
| write.test | 10 | 0.001541s | 0.001488s | 0.001542s | byte equality observed |
| write_at.test | 10 | 0.001670s | 0.001652s | 0.001633s | byte equality observed |
| write_at_select.test | 10 | 0.001675s | 0.001624s | 0.001650s | byte equality observed |
| write_select.test | 10 | 0.001484s | 0.001520s | 0.001443s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
