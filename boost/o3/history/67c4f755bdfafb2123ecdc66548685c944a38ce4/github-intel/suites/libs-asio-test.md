# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.645203 | 3.397645 | 2.924188 | 0.001798 | 0.001830 | 0.002008 |
| any_completion_executor_select.test | RUN | 0.648051 | 3.385485 | 3.067365 | 0.001994 | 0.001771 | 0.001818 |
| any_completion_handler.test | RUN | 0.628195 | 3.096390 | 2.712740 | 0.001396 | 0.001219 | 0.001310 |
| any_completion_handler_select.test | RUN | 0.632806 | 3.176105 | 2.881037 | 0.001389 | 0.001368 | 0.001415 |
| any_io_executor.test | RUN | 0.666948 | 3.622795 | 3.165467 | 0.002000 | 0.001603 | 0.001548 |
| any_io_executor_select.test | RUN | 0.677374 | 3.563155 | 3.293002 | 0.001586 | 0.001848 | 0.001835 |
| append.test | RUN | 0.531569 | 2.876232 | 2.428088 | 0.001224 | 0.001477 | 0.001206 |
| append_select.test | RUN | 0.532312 | 2.985634 | 2.366695 | 0.001291 | 0.001424 | 0.001292 |
| as_tuple.test | RUN | 0.686059 | 3.525712 | 3.359461 | 0.001500 | 0.001443 | 0.001357 |
| as_tuple_select.test | RUN | 0.694280 | 3.465925 | 3.356453 | 0.001347 | 0.001445 | 0.001272 |
| associated_allocator.test | LINK | 0.133674 | 0.288333 | 0.355111 | — | — | — |
| associated_allocator_select.test | LINK | 0.131763 | 0.283931 | 0.351442 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.145068 | 0.307564 | 0.377627 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.144787 | 0.311898 | 0.379822 | — | — | — |
| associated_executor.test | LINK | 0.209743 | 0.537578 | 0.626200 | — | — | — |
| associated_executor_select.test | LINK | 0.213987 | 0.533033 | 0.631635 | — | — | — |
| associated_immediate_executor.test | LINK | 0.193380 | 0.498635 | 0.572122 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.192328 | 0.499586 | 0.573859 | — | — | — |
| associator.test | LINK | 0.107496 | 0.230844 | 0.293487 | — | — | — |
| associator_select.test | LINK | 0.103997 | 0.236042 | 0.299747 | — | — | — |
| awaitable.test | LINK | 0.104489 | 0.240096 | 0.296008 | — | — | — |
| awaitable_select.test | LINK | 0.103831 | 0.235338 | 0.290883 | — | — | — |
| basic_datagram_socket.test | LINK | 0.338263 | 0.758031 | 1.095364 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.341625 | 0.786232 | 1.122106 | — | — | — |
| basic_deadline_timer.test | LINK | 0.399550 | 0.874576 | 1.264645 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.401209 | 0.914377 | 1.282201 | — | — | — |
| basic_file.test | LINK | 0.108883 | 0.238637 | 0.284640 | — | — | — |
| basic_file_select.test | LINK | 0.106779 | 0.235531 | 0.288789 | — | — | — |
| basic_random_access_file.test | LINK | 0.108224 | 0.238620 | 0.300287 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.108755 | 0.228768 | 0.297111 | — | — | — |
| basic_raw_socket.test | LINK | 0.338301 | 0.753792 | 1.089882 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.341607 | 0.772014 | 1.120306 | — | — | — |
| basic_readable_pipe.test | LINK | 0.323290 | 0.717304 | 0.954936 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.331892 | 0.781077 | 1.161069 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.337375 | 0.750184 | 1.094836 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.341062 | 0.770925 | 1.124990 | — | — | — |
| basic_signal_set.test | LINK | 0.311516 | 0.690024 | 0.868986 | — | — | — |
| basic_signal_set_select.test | LINK | 0.322516 | 0.744701 | 1.090105 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.340898 | 0.754617 | 1.104428 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.350647 | 0.780559 | 1.131193 | — | — | — |
| basic_stream_file.test | LINK | 0.105442 | 0.237531 | 0.296919 | — | — | — |
| basic_stream_file_select.test | LINK | 0.103346 | 0.241966 | 0.296124 | — | — | — |
| basic_stream_socket.test | LINK | 0.337650 | 0.758672 | 1.097480 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.342708 | 0.771665 | 1.132345 | — | — | — |
| basic_streambuf.test | LINK | 0.161409 | 0.344887 | 0.425525 | — | — | — |
| basic_streambuf_select.test | LINK | 0.161728 | 0.342259 | 0.423811 | — | — | — |
| basic_waitable_timer.test | LINK | 0.318546 | 0.713825 | 1.049262 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.318763 | 0.729414 | 1.051042 | — | — | — |
| basic_writable_pipe.test | LINK | 0.319504 | 0.723836 | 0.964145 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.332515 | 0.771029 | 1.161965 | — | — | — |
| bind_allocator.test | RUN | 0.569672 | 2.907908 | 2.601089 | 0.001728 | 0.001667 | 0.001725 |
| bind_allocator_select.test | RUN | 0.583751 | 2.988511 | 2.629495 | 0.001213 | 0.001720 | 0.001597 |
| bind_cancellation_slot.test | RUN | 0.582509 | 2.990145 | 2.634067 | 0.000892 | 0.000961 | 0.001010 |
| bind_cancellation_slot_select.test | RUN | 0.597076 | 2.983031 | 2.563530 | 0.000896 | 0.000972 | 0.000971 |
| bind_executor.test | RUN | 0.392437 | 2.029628 | 1.678221 | 0.001624 | 0.001587 | 0.001620 |
| bind_executor_select.test | RUN | 0.397340 | 2.035780 | 1.657089 | 0.001295 | 0.001378 | 0.001427 |
| bind_immediate_executor.test | RUN | 0.293484 | 1.660561 | 1.059944 | 0.000986 | 0.000911 | 0.000976 |
| bind_immediate_executor_select.test | RUN | 0.302651 | 1.624157 | 1.151627 | 0.000966 | 0.000899 | 0.000903 |
| buffer.test | RUN | 0.192816 | 0.683212 | 0.617120 | 0.000942 | 0.000906 | 0.000846 |
| buffer_select.test | RUN | 0.194194 | 0.684585 | 0.616687 | 0.000878 | 0.000905 | 0.000842 |
| buffer_registration.test | LINK | 0.133979 | 0.338411 | 0.358238 | — | — | — |
| buffer_registration_select.test | LINK | 0.133433 | 0.335591 | 0.357816 | — | — | — |
| buffered_read_stream.test | RUN | 0.679127 | 4.460107 | 3.751671 | 0.001279 | 0.001630 | 0.001415 |
| buffered_read_stream_select.test | RUN | 0.693900 | 4.599437 | 3.595463 | 0.001134 | 0.001529 | 0.001694 |
| buffered_stream.test | RUN | 1.017568 | 7.183122 | 6.679975 | 0.001762 | 0.001713 | 0.001808 |
| buffered_stream_select.test | RUN | 1.033562 | 7.188911 | 6.441182 | 0.001506 | 0.001614 | 0.001716 |
| buffered_write_stream.test | RUN | 1.179320 | 6.176997 | 5.696225 | 0.001796 | 0.001593 | 0.001623 |
| buffered_write_stream_select.test | RUN | 1.191568 | 6.282209 | 5.522703 | 0.001736 | 0.001737 | 0.001494 |
| buffers_iterator.test | RUN | 0.290860 | 0.546342 | 0.881861 | 0.001222 | 0.001190 | 0.001225 |
| buffers_iterator_select.test | RUN | 0.289399 | 0.531023 | 0.885076 | 0.001150 | 0.001203 | 0.001200 |
| cancel_after.test | RUN | 0.913427 | 4.783934 | 4.110326 | 0.003531 | 0.003010 | 0.003451 |
| cancel_after_select.test | RUN | 0.933934 | 4.768229 | 4.067338 | 0.003266 | 0.002434 | 0.002941 |
| cancel_at.test | RUN | 0.830313 | 4.325097 | 4.123588 | 0.003034 | 0.002480 | 0.003051 |
| cancel_at_select.test | RUN | 0.807553 | 4.231771 | 4.090680 | 0.002638 | 0.002403 | 0.002974 |
| cancellation_signal.test | LINK | 0.095869 | 0.198832 | 0.270505 | — | — | — |
| cancellation_signal_select.test | LINK | 0.098123 | 0.197801 | 0.326500 | — | — | — |
| cancellation_state.test | LINK | 0.111946 | 0.195487 | 0.375948 | — | — | — |
| cancellation_state_select.test | LINK | 0.134277 | 0.196532 | 0.373012 | — | — | — |
| cancellation_type.test | LINK | 0.109174 | 0.157302 | 0.289951 | — | — | — |
| cancellation_type_select.test | LINK | 0.104792 | 0.156181 | 0.285334 | — | — | — |
| co_composed.test | RUN | 0.106439 | 0.155446 | 0.288667 | 0.001221 | 0.000839 | 0.001166 |
| co_composed_select.test | RUN | 0.107427 | 0.156726 | 0.286064 | 0.001494 | 0.001213 | 0.001183 |
| co_spawn.test | LINK | 0.105584 | 0.197861 | 0.289134 | — | — | — |
| co_spawn_select.test | LINK | 0.105507 | 0.230696 | 0.288295 | — | — | — |
| completion_condition.test | LINK | 0.142189 | 0.365037 | 0.385251 | — | — | — |
| completion_condition_select.test | LINK | 0.138545 | 0.359172 | 0.395992 | — | — | — |
| compose.test | RUN | 0.730099 | 3.690616 | 3.322455 | 0.001933 | 0.001746 | 0.001699 |
| compose_select.test | RUN | 0.740030 | 3.640496 | 3.289768 | 0.001379 | 0.001602 | 0.001631 |
| composed.test | RUN | 0.714397 | 3.651915 | 3.227492 | 0.001588 | 0.001321 | 0.001479 |
| composed_select.test | RUN | 0.688304 | 3.614420 | 3.207197 | 0.001446 | 0.001217 | 0.001432 |
| config.test | RUN | 0.346821 | 2.370878 | 1.429191 | 0.001475 | 0.001296 | 0.001239 |
| config_select.test | RUN | 0.376959 | 2.454322 | 1.618265 | 0.001340 | 0.001348 | 0.001186 |
| connect.test | LINK | 1.296815 | 7.825460 | 6.929847 | — | — | — |
| connect_select.test | LINK | 1.323159 | 7.811796 | 6.938953 | — | — | — |
| connect_pipe.test | RUN | 0.600423 | 2.950028 | 2.571908 | 0.001429 | 0.001378 | 0.001274 |
| connect_pipe_select.test | RUN | 0.625848 | 3.068994 | 2.748934 | 0.001248 | 0.001254 | 0.001427 |
| consign.test | RUN | 0.523752 | 2.871780 | 2.381682 | 0.001442 | 0.001192 | 0.001228 |
| consign_select.test | RUN | 0.534820 | 2.942504 | 2.338387 | 0.001349 | 0.001392 | 0.001295 |
| coroutine.test | LINK | 0.115407 | 0.274955 | 0.325557 | — | — | — |
| coroutine_select.test | LINK | 0.115832 | 0.280609 | 0.329438 | — | — | — |
| deadline_timer.test | RUN | 0.784049 | 3.804864 | 3.330384 | 0.002629 | 0.002875 | 0.003004 |
| deadline_timer_select.test | RUN | 0.788520 | 3.777229 | 3.322639 | 0.002572 | 0.002459 | 0.002177 |
| deferred.test | RUN | 0.118108 | 0.253503 | 0.314427 | 0.001332 | 0.001197 | 0.001126 |
| deferred_select.test | RUN | 0.121147 | 0.257598 | 0.318120 | 0.001320 | 0.001262 | 0.001240 |
| detached.test | LINK | 0.136630 | 0.283948 | 0.348711 | — | — | — |
| detached_select.test | LINK | 0.136720 | 0.285217 | 0.349992 | — | — | — |
| disposition.test | RUN | 0.196656 | 0.695462 | 0.645782 | 0.000949 | 0.001257 | 0.001221 |
| disposition_select.test | RUN | 0.173360 | 0.685973 | 0.651943 | 0.000956 | 0.001279 | 0.001309 |
| error.test | RUN | 0.123504 | 0.659003 | 0.576406 | 0.000913 | 0.001210 | 0.001209 |
| error_select.test | RUN | 0.120262 | 0.660788 | 0.577277 | 0.000935 | 0.001237 | 0.001210 |
| file_base.test | LINK | 0.145665 | 0.542496 | 0.638452 | — | — | — |
| file_base_select.test | LINK | 0.146015 | 0.541967 | 0.534718 | — | — | — |
| fwd_first.test | LINK | 0.345110 | 0.932349 | 1.131600 | — | — | — |
| fwd_last.test | LINK | 0.341774 | 0.820296 | 1.141286 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.127819 | 0.312962 | 0.410015 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.124944 | 0.312495 | 0.411984 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.577208 | 2.937267 | 2.408903 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.571270 | 3.028192 | 2.386539 | — | — | — |
| generic_raw_protocol.test | LINK | 0.578590 | 2.940347 | 2.403520 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.574409 | 3.036857 | 2.397571 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.497477 | 2.478916 | 2.060915 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.498703 | 2.511890 | 2.052943 | — | — | — |
| generic_stream_protocol.test | LINK | 0.530213 | 2.675131 | 2.202398 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.529593 | 2.738982 | 2.211487 | — | — | — |
| high_resolution_timer.test | LINK | 0.216654 | 0.465765 | 0.643150 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.218981 | 0.480060 | 0.657392 | — | — | — |
| immediate.test | LINK | 0.148882 | 0.359064 | 0.396715 | — | — | — |
| immediate_select.test | LINK | 0.152244 | 0.363024 | 0.395542 | — | — | — |
| inline_executor.test | RUN | 0.184916 | 0.570225 | 0.603251 | 0.000926 | 0.000938 | 0.000885 |
| inline_executor_select.test | RUN | 0.182752 | 0.564807 | 0.596241 | 0.000891 | 0.000946 | 0.000949 |
| inline_or_executor.test | RUN | 0.319383 | 1.728803 | 1.205945 | 0.000939 | 0.000918 | 0.000894 |
| inline_or_executor_select.test | RUN | 0.330520 | 1.762531 | 1.297041 | 0.000935 | 0.000901 | 0.000976 |
| io_context.test | RUN | 0.474777 | 2.641158 | 2.069334 | 0.001914 | 0.001848 | 0.001862 |
| io_context_select.test | RUN | 0.483400 | 2.583579 | 2.040335 | 0.001540 | 0.001771 | 0.001765 |
| io_context_strand.test | RUN | 0.427932 | 2.230688 | 1.806964 | 0.001654 | 0.001639 | 0.001710 |
| io_context_strand_select.test | RUN | 0.434124 | 2.197933 | 1.783347 | 0.001595 | 0.001602 | 0.001560 |
| ip_address.test | LINK | 0.151142 | 0.507646 | 0.638080 | — | — | — |
| ip_address_select.test | LINK | 0.150903 | 0.507041 | 0.524470 | — | — | — |
| ip_address_v4.test | LINK | 0.153595 | 0.534349 | 0.911988 | — | — | — |
| ip_address_v4_select.test | LINK | 0.154393 | 0.530140 | 0.893833 | — | — | — |
| ip_address_v6.test | LINK | 0.198911 | 0.695161 | 1.089936 | — | — | — |
| ip_address_v6_select.test | LINK | 0.200703 | 0.697778 | 1.107251 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.130512 | 0.331567 | 0.710166 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.129766 | 0.332045 | 0.696173 | — | — | — |
| ip_basic_resolver.test | LINK | 0.220075 | 0.718714 | 1.055123 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.225189 | 0.732035 | 1.072207 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.072874 | 0.155206 | 0.299435 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.072120 | 0.201878 | 0.291581 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.127335 | 0.484750 | 0.676394 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.126577 | 0.491246 | 0.682639 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.120652 | 0.471478 | 0.644835 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.120541 | 0.467412 | 0.653796 | — | — | — |
| ip_host_name.test | RUN | 0.135435 | 0.641668 | 0.746704 | 0.000883 | 0.001216 | 0.001099 |
| ip_host_name_select.test | RUN | 0.134052 | 0.643788 | 0.746774 | 0.000895 | 0.001296 | 0.001050 |
| ip_icmp.test | RUN | 0.713173 | 6.122214 | 4.917260 | 0.000913 | 0.001238 | 0.001098 |
| ip_icmp_select.test | RUN | 0.708713 | 6.330755 | 4.791435 | 0.000906 | 0.001255 | 0.001117 |
| ip_multicast.test | RUN | 0.405705 | 3.127113 | 2.741357 | 0.001030 | 0.001398 | 0.001344 |
| ip_multicast_select.test | RUN | 0.412751 | 3.078434 | 2.730768 | 0.000981 | 0.001380 | 0.001309 |
| ip_resolver_query_base.test | LINK | 0.080478 | 0.253215 | 0.314172 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.081624 | 0.257729 | 0.305850 | — | — | — |
| ip_tcp.test | RUN | 1.055624 | 9.198439 | 7.591633 | 0.001278 | 0.001607 | 0.001678 |
| ip_tcp_select.test | RUN | 1.065400 | 9.512889 | 7.292957 | 0.001171 | 0.001746 | 0.001680 |
| ip_udp.test | RUN | 0.747103 | 6.565609 | 5.232419 | 0.001076 | 0.001330 | 0.001239 |
| ip_udp_select.test | RUN | 0.749167 | 6.672425 | 5.057152 | 0.001046 | 0.001404 | 0.001362 |
| ip_unicast.test | RUN | 0.366307 | 2.810837 | 2.427004 | 0.000986 | 0.001402 | 0.001274 |
| ip_unicast_select.test | RUN | 0.368058 | 2.838407 | 2.399409 | 0.000971 | 0.001370 | 0.001280 |
| ip_v6_only.test | RUN | 0.374678 | 2.936969 | 2.530328 | 0.001000 | 0.001337 | 0.001292 |
| ip_v6_only_select.test | RUN | 0.377164 | 2.991652 | 2.493607 | 0.000924 | 0.001326 | 0.001177 |
| is_read_buffered.test | RUN | 0.250836 | 0.849799 | 1.295470 | 0.000892 | 0.001291 | 0.001041 |
| is_read_buffered_select.test | RUN | 0.248874 | 0.879648 | 1.315878 | 0.000909 | 0.001234 | 0.001033 |
| is_write_buffered.test | RUN | 0.251678 | 0.853372 | 1.247391 | 0.000867 | 0.001071 | 0.000964 |
| is_write_buffered_select.test | RUN | 0.253638 | 0.871944 | 1.277540 | 0.000871 | 0.001397 | 0.000944 |
| local_basic_endpoint.test | LINK | 0.124042 | 0.474301 | 0.656782 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.123513 | 0.478418 | 0.650935 | — | — | — |
| local_connect_pair.test | LINK | 0.340795 | 2.849477 | 2.281442 | — | — | — |
| local_connect_pair_select.test | LINK | 0.346195 | 2.836337 | 2.241833 | — | — | — |
| local_datagram_protocol.test | LINK | 0.482506 | 3.687247 | 3.184508 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.490486 | 3.675328 | 3.101954 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.489406 | 3.636312 | 3.164787 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.492210 | 3.706215 | 3.150368 | — | — | — |
| local_stream_protocol.test | LINK | 0.449662 | 3.455168 | 2.978106 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.457938 | 3.495169 | 2.955259 | — | — | — |
| placeholders.test | LINK | 0.075710 | 0.249724 | 0.310007 | — | — | — |
| placeholders_select.test | LINK | 0.077833 | 0.249857 | 0.306228 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.217545 | 0.715136 | 0.946449 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.225667 | 0.766856 | 1.148289 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.217320 | 0.720993 | 0.947159 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.222756 | 0.767766 | 1.147588 | — | — | — |
| posix_descriptor_base.test | LINK | 0.083382 | 0.262556 | 0.307406 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.085315 | 0.259476 | 0.306397 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.458015 | 3.567207 | 2.988770 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.470298 | 3.644295 | 3.054979 | — | — | — |
| prepend.test | RUN | 0.487210 | 2.882861 | 2.367292 | 0.001302 | 0.001284 | 0.001334 |
| prepend_select.test | RUN | 0.508180 | 2.951518 | 2.343129 | 0.001107 | 0.001318 | 0.001123 |
| random_access_file.test | LINK | 0.296611 | 0.649418 | 0.776647 | — | — | — |
| random_access_file_select.test | LINK | 0.308523 | 0.698508 | 0.962380 | — | — | — |
| read.test | RUN | 2.821368 | 18.291822 | 13.675654 | 0.001852 | 0.001816 | 0.001752 |
| read_select.test | RUN | 2.831917 | 18.220348 | 13.930119 | 0.001439 | 0.001758 | 0.001768 |
| read_at.test | RUN | 2.736711 | 23.840709 | 18.304309 | 0.002309 | 0.002322 | 0.002085 |
| read_at_select.test | RUN | 2.752935 | 23.554839 | 18.485948 | 0.002019 | 0.002328 | 0.002068 |
| read_until.test | RUN | 1.205510 | 7.115111 | 5.268046 | 0.001586 | 0.001411 | 0.001294 |
| read_until_select.test | RUN | 1.211545 | 7.137852 | 5.420155 | 0.001352 | 0.001435 | 0.001338 |
| readable_pipe.test | LINK | 0.542545 | 2.934774 | 2.398159 | — | — | — |
| readable_pipe_select.test | LINK | 0.563944 | 3.053365 | 2.522375 | — | — | — |
| recycling_allocator.test | RUN | 0.156665 | 0.410858 | 0.471100 | 0.001294 | 0.001176 | 0.001260 |
| recycling_allocator_select.test | RUN | 0.155009 | 0.408427 | 0.473160 | 0.001153 | 0.001304 | 0.001236 |
| redirect_disposition.test | LINK | 0.725486 | 4.109810 | 3.671848 | — | — | — |
| redirect_disposition_select.test | LINK | 0.732339 | 4.066021 | 3.628114 | — | — | — |
| redirect_error.test | LINK | 0.645622 | 3.385379 | 3.178974 | — | — | — |
| redirect_error_select.test | LINK | 0.654779 | 3.346745 | 3.144567 | — | — | — |
| registered_buffer.test | LINK | 0.152716 | 0.331206 | 0.423539 | — | — | — |
| registered_buffer_select.test | LINK | 0.155800 | 0.327446 | 0.415027 | — | — | — |
| signal_set.test | RUN | 0.525521 | 2.847717 | 2.238532 | 0.001248 | 0.001356 | 0.001337 |
| signal_set_select.test | RUN | 0.550643 | 2.980909 | 2.471169 | 0.001344 | 0.001377 | 0.001332 |
| signal_set_base.test | LINK | 0.118738 | 0.262050 | 0.308366 | — | — | — |
| signal_set_base_select.test | LINK | 0.122960 | 0.265183 | 0.305759 | — | — | — |
| socket_base.test | RUN | 0.685558 | 4.152080 | 3.343292 | 0.001378 | 0.001531 | 0.001367 |
| socket_base_select.test | RUN | 0.697388 | 4.047499 | 3.309521 | 0.001317 | 0.001388 | 0.001137 |
| spawn.test | RUN | 1.148842 | 6.941841 | 5.844485 | 0.001470 | 0.001574 | 0.001526 |
| spawn_select.test | RUN | 1.151306 | 6.929925 | 5.878593 | 0.001430 | 0.001470 | 0.001509 |
| static_thread_pool.test | RUN | 0.281026 | 0.644397 | 0.778243 | 0.001262 | 0.001335 | 0.001262 |
| static_thread_pool_select.test | RUN | 0.297987 | 0.679188 | 0.979685 | 0.001189 | 0.001143 | 0.001419 |
| steady_timer.test | LINK | 0.319083 | 0.696698 | 1.028783 | — | — | — |
| steady_timer_select.test | LINK | 0.326809 | 0.723369 | 1.057762 | — | — | — |
| strand.test | RUN | 0.712966 | 3.909525 | 3.473789 | 0.001892 | 0.002132 | 0.001884 |
| strand_select.test | RUN | 0.734092 | 3.852490 | 3.461661 | 0.001607 | 0.001988 | 0.002084 |
| stream_file.test | LINK | 0.303227 | 0.620535 | 0.787559 | — | — | — |
| stream_file_select.test | LINK | 0.314363 | 0.586931 | 0.985234 | — | — | — |
| streambuf.test | RUN | 0.185473 | 0.362720 | 0.558826 | 0.001002 | 0.000963 | 0.001382 |
| streambuf_select.test | RUN | 0.187370 | 0.362190 | 0.468369 | 0.000864 | 0.000873 | 0.000875 |
| system_timer.test | LINK | 0.467193 | 2.479414 | 2.079860 | — | — | — |
| system_timer_select.test | LINK | 0.465876 | 2.435426 | 2.000579 | — | — | — |
| system_context.test | LINK | 0.193985 | 0.415564 | 0.468290 | — | — | — |
| system_context_select.test | LINK | 0.200003 | 0.440510 | 0.582965 | — | — | — |
| system_executor.test | LINK | 0.265656 | 1.402673 | 0.943819 | — | — | — |
| system_executor_select.test | LINK | 0.275313 | 1.376391 | 1.050662 | — | — | — |
| this_coro.test | LINK | 0.073953 | 0.155667 | 0.181547 | — | — | — |
| this_coro_select.test | LINK | 0.070534 | 0.153528 | 0.181326 | — | — | — |
| thread_pool.test | RUN | 0.318707 | 1.803886 | 1.234102 | 0.001527 | 0.001528 | 0.001535 |
| thread_pool_select.test | RUN | 0.327634 | 1.820026 | 1.322401 | 0.001469 | 0.001525 | 0.001426 |
| time_traits.test | LINK | 0.160824 | 0.331342 | 0.373038 | — | — | — |
| time_traits_select.test | LINK | 0.159846 | 0.338454 | 0.371668 | — | — | — |
| ts_buffer.test | LINK | 0.155591 | 0.546610 | 0.395780 | — | — | — |
| ts_buffer_select.test | LINK | 0.154565 | 0.541059 | 0.394588 | — | — | — |
| ts_executor.test | LINK | 0.225343 | 0.695400 | 0.618056 | — | — | — |
| ts_executor_select.test | LINK | 0.232952 | 0.818924 | 0.747200 | — | — | — |
| ts_internet.test | LINK | 0.244676 | 0.837389 | 0.924990 | — | — | — |
| ts_internet_select.test | LINK | 0.251547 | 0.861153 | 1.048969 | — | — | — |
| ts_io_context.test | LINK | 0.197805 | 0.635643 | 0.760534 | — | — | — |
| ts_io_context_select.test | LINK | 0.205069 | 0.680502 | 0.966619 | — | — | — |
| ts_net.test | LINK | 0.291012 | 1.002841 | 1.533357 | — | — | — |
| ts_net_select.test | LINK | 0.303679 | 1.034015 | 1.562676 | — | — | — |
| ts_netfwd.test | LINK | 0.293901 | 0.993365 | 1.525704 | — | — | — |
| ts_netfwd_select.test | LINK | 0.299874 | 1.036491 | 1.574683 | — | — | — |
| ts_socket.test | LINK | 0.240111 | 0.790086 | 1.173616 | — | — | — |
| ts_socket_select.test | LINK | 0.243493 | 0.810720 | 1.193881 | — | — | — |
| ts_timer.test | LINK | 0.211561 | 0.713222 | 1.031780 | — | — | — |
| ts_timer_select.test | LINK | 0.215737 | 0.730264 | 1.051752 | — | — | — |
| use_awaitable.test | LINK | 0.069474 | 0.231771 | 0.292034 | — | — | — |
| use_awaitable_select.test | LINK | 0.072077 | 0.234079 | 0.294028 | — | — | — |
| wait_traits.test | LINK | 0.071002 | 0.241100 | 0.289545 | — | — | — |
| wait_traits_select.test | LINK | 0.070338 | 0.236417 | 0.287938 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.070409 | 0.238430 | 0.288688 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.070251 | 0.237930 | 0.290256 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.070420 | 0.237325 | 0.279626 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.071593 | 0.233417 | 0.289019 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.068784 | 0.235482 | 0.288311 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.068806 | 0.232302 | 0.285421 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.068002 | 0.230261 | 0.289458 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.069498 | 0.234563 | 0.292901 | — | — | — |
| windows_object_handle.test | LINK | 0.196355 | 0.649203 | 0.772303 | — | — | — |
| windows_object_handle_select.test | LINK | 0.204576 | 0.689718 | 0.955511 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.204911 | 0.684191 | 0.843731 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.213725 | 0.726641 | 1.038805 | — | — | — |
| windows_random_access_handle.test | LINK | 0.197837 | 0.649743 | 0.780886 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.205007 | 0.687877 | 0.970488 | — | — | — |
| windows_stream_handle.test | LINK | 0.199086 | 0.647535 | 0.779366 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.204289 | 0.686174 | 0.970582 | — | — | — |
| writable_pipe.test | LINK | 0.373081 | 2.853068 | 2.447655 | — | — | — |
| writable_pipe_select.test | LINK | 0.384430 | 2.989612 | 2.581309 | — | — | — |
| write.test | RUN | 2.650794 | 14.962428 | 13.557101 | 0.001834 | 0.001664 | 0.001679 |
| write_select.test | RUN | 2.741350 | 14.938807 | 13.698630 | 0.001850 | 0.001798 | 0.001671 |
| write_at.test | RUN | 2.617889 | 20.074346 | 17.267817 | 0.002030 | 0.001838 | 0.001748 |
| write_at_select.test | RUN | 2.670566 | 20.201375 | 17.413749 | 0.001876 | 0.001973 | 0.001896 |
| any_executor.test | RUN | 0.903668 | 6.514060 | 5.604814 | 0.001665 | 0.001880 | 0.001739 |
| blocking.test | RUN | 1.574396 | 8.875415 | 11.266623 | 0.003086 | 0.003133 | 0.003096 |
| blocking_adaptation.test | RUN | 0.766853 | 3.733309 | 5.116546 | 0.001941 | 0.002072 | 0.002022 |
| context_as.test | RUN | 0.450603 | 2.639742 | 1.739391 | 0.001346 | 0.001261 | 0.001425 |
| executor.test | RUN | 0.110972 | 0.246482 | 0.303363 | 0.001174 | 0.001315 | 0.001233 |
| inline_exception_handling.test | RUN | 1.440076 | 8.235777 | 11.391729 | 0.002235 | 0.002305 | 0.002274 |
| invocable_archetype.test | RUN | 0.106322 | 0.235393 | 0.288148 | 0.001226 | 0.001115 | 0.001260 |
| mapping.test | RUN | 1.566102 | 7.904973 | 10.882428 | 0.002300 | 0.002344 | 0.002341 |
| outstanding_work.test | RUN | 0.713016 | 3.548096 | 4.880453 | 0.002063 | 0.001874 | 0.002000 |
| prefer_only.test | RUN | 0.247686 | 1.395123 | 1.077110 | 0.001312 | 0.001340 | 0.001131 |
| relationship.test | RUN | 0.559003 | 3.448783 | 4.951208 | 0.001460 | 0.002110 | 0.002050 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.015×, 0.986× | 1.005× |
| clang | 0.979×† | 1.011×, 0.948× | 0.956× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 5 | 0.001219s | 0.001218s | 0.001220s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001209s | 0.001185s | 0.001182s | byte equality observed |
| any_completion_handler.test | 10 | 0.000999s | 0.000981s | 0.000989s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001001s | 0.001010s | 0.000997s | byte equality observed |
| any_io_executor.test | 9 | 0.001191s | 0.001197s | 0.001199s | byte equality observed |
| any_io_executor_select.test | 6 | 0.001204s | 0.001146s | 0.001211s | byte equality observed |
| append.test | 10 | 0.000958s | 0.000942s | 0.000949s | byte equality observed |
| append_select.test | 10 | 0.000939s | 0.000935s | 0.000926s | byte equality observed |
| as_tuple.test | 7 | 0.001027s | 0.001010s | 0.001020s | byte equality observed |
| as_tuple_select.test | 10 | 0.000946s | 0.000899s | 0.000936s | byte equality observed |
| bind_allocator.test | 1 | 0.001384s | 0.001364s | 0.001355s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001138s | 0.001066s | 0.001093s | byte equality observed |
| bind_cancellation_slot.test | 7 | 0.000870s | 0.000838s | 0.000846s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000789s | 0.000781s | 0.000778s | byte equality observed |
| bind_executor.test | 1 | 0.001393s | 0.001319s | 0.001282s | byte equality observed |
| bind_executor_select.test | 1 | 0.001680s | 0.001342s | 0.001394s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000877s | 0.000827s | 0.000875s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000858s | 0.000862s | 0.000833s | byte equality observed |
| buffer.test | 10 | 0.000832s | 0.000836s | 0.000791s | byte equality observed |
| buffer_select.test | 10 | 0.000811s | 0.000804s | 0.000804s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001000s | 0.001016s | 0.000999s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001014s | 0.000990s | 0.000985s | byte equality observed |
| buffered_stream.test | 10 | 0.001016s | 0.000959s | 0.000983s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000992s | 0.000986s | 0.000984s | byte equality observed |
| buffered_write_stream.test | 10 | 0.000993s | 0.000993s | 0.001004s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000989s | 0.000980s | 0.000993s | byte equality observed |
| buffers_iterator.test | 10 | 0.000799s | 0.000792s | 0.000796s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000762s | 0.000741s | 0.000767s | byte equality observed |
| cancel_after.test | 1 | 0.002656s | 0.002245s | 0.002523s | byte equality observed |
| cancel_after_select.test | 1 | 0.002350s | 0.002102s | 0.002162s | byte equality observed |
| cancel_at.test | 1 | 0.003024s | 0.002644s | 0.002788s | byte equality observed |
| cancel_at_select.test | 1 | 0.002880s | 0.002357s | 0.002533s | byte equality observed |
| co_composed.test | 10 | 0.000842s | 0.000804s | 0.000816s | byte equality observed |
| co_composed_select.test | 10 | 0.000773s | 0.000745s | 0.000773s | byte equality observed |
| compose.test | 1 | 0.001377s | 0.001305s | 0.001289s | byte equality observed |
| compose_select.test | 1 | 0.001142s | 0.001080s | 0.001114s | byte equality observed |
| composed.test | 1 | 0.001655s | 0.001406s | 0.001386s | byte equality observed |
| composed_select.test | 1 | 0.001242s | 0.001133s | 0.001119s | byte equality observed |
| config.test | 10 | 0.000878s | 0.000840s | 0.000840s | byte equality observed |
| config_select.test | 10 | 0.000878s | 0.000878s | 0.000846s | byte equality observed |
| connect_pipe.test | 10 | 0.000858s | 0.000874s | 0.000893s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000870s | 0.000863s | 0.000830s | byte equality observed |
| consign.test | 10 | 0.000859s | 0.000871s | 0.000852s | byte equality observed |
| consign_select.test | 10 | 0.000799s | 0.000797s | 0.000797s | byte equality observed |
| deadline_timer.test | 1 | 0.002164s | 0.002093s | 0.002021s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001805s | 0.001858s | 0.001802s | byte equality observed |
| deferred.test | 10 | 0.000805s | 0.000802s | 0.000778s | byte equality observed |
| deferred_select.test | 10 | 0.000735s | 0.000729s | 0.000719s | byte equality observed |
| disposition.test | 10 | 0.000778s | 0.000767s | 0.000761s | byte equality observed |
| disposition_select.test | 10 | 0.000780s | 0.000766s | 0.000755s | byte equality observed |
| error.test | 10 | 0.000759s | 0.000753s | 0.000733s | byte equality observed |
| error_select.test | 10 | 0.000759s | 0.000756s | 0.000730s | byte equality observed |
| inline_executor.test | 10 | 0.000765s | 0.000744s | 0.000733s | byte equality observed |
| inline_executor_select.test | 10 | 0.000760s | 0.000748s | 0.000732s | byte equality observed |
| inline_or_executor.test | 10 | 0.000770s | 0.000763s | 0.000738s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000764s | 0.000769s | 0.000736s | byte equality observed |
| io_context.test | 1 | 0.001674s | 0.001682s | 0.001793s | byte equality observed |
| io_context_select.test | 1 | 0.001922s | 0.001642s | 0.001809s | byte equality observed |
| io_context_strand.test | 1 | 0.001978s | 0.002132s | 0.001959s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001665s | 0.001584s | 0.001700s | byte equality observed |
| ip_host_name.test | 10 | 0.000827s | 0.000832s | 0.000824s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000751s | 0.000739s | 0.000743s | byte equality observed |
| ip_icmp.test | 10 | 0.000767s | 0.000768s | 0.000759s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000765s | 0.000774s | 0.000758s | byte equality observed |
| ip_multicast.test | 10 | 0.000833s | 0.000829s | 0.000830s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000815s | 0.000818s | 0.000805s | byte equality observed |
| ip_tcp.test | 10 | 0.001028s | 0.001035s | 0.001026s | byte equality observed |
| ip_tcp_select.test | 10 | 0.000991s | 0.000999s | 0.000982s | byte equality observed |
| ip_udp.test | 10 | 0.000837s | 0.000835s | 0.000829s | byte equality observed |
| ip_udp_select.test | 10 | 0.000835s | 0.000834s | 0.000825s | byte equality observed |
| ip_unicast.test | 10 | 0.000797s | 0.000799s | 0.000794s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000789s | 0.000796s | 0.000786s | byte equality observed |
| ip_v6_only.test | 10 | 0.000800s | 0.000801s | 0.000791s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000787s | 0.000790s | 0.000782s | byte equality observed |
| is_read_buffered.test | 10 | 0.000752s | 0.000725s | 0.000726s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000742s | 0.000721s | 0.000721s | byte equality observed |
| is_write_buffered.test | 10 | 0.000746s | 0.000729s | 0.000717s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000720s | 0.000718s | 0.000728s | byte equality observed |
| prepend.test | 10 | 0.000791s | 0.000807s | 0.000784s | byte equality observed |
| prepend_select.test | 10 | 0.000772s | 0.000781s | 0.000765s | byte equality observed |
| read.test | 10 | 0.001109s | 0.001115s | 0.001057s | byte equality observed |
| read_at.test | 10 | 0.001325s | 0.001421s | 0.001292s | byte equality observed |
| read_at_select.test | 10 | 0.001324s | 0.001433s | 0.001291s | byte equality observed |
| read_select.test | 10 | 0.001121s | 0.001146s | 0.001050s | byte equality observed |
| read_until.test | 10 | 0.000936s | 0.000942s | 0.000867s | byte equality observed |
| read_until_select.test | 10 | 0.000961s | 0.000950s | 0.000864s | byte equality observed |
| recycling_allocator.test | 10 | 0.000796s | 0.000814s | 0.000735s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000789s | 0.000806s | 0.000736s | byte equality observed |
| signal_set.test | 10 | 0.000834s | 0.000849s | 0.000782s | byte equality observed |
| signal_set_select.test | 10 | 0.000819s | 0.000840s | 0.000802s | byte equality observed |
| socket_base.test | 10 | 0.000897s | 0.000896s | 0.000867s | byte equality observed |
| socket_base_select.test | 10 | 0.000871s | 0.000881s | 0.000877s | byte equality observed |
| spawn.test | 10 | 0.000961s | 0.000974s | 0.000959s | byte equality observed |
| spawn_select.test | 10 | 0.000953s | 0.000960s | 0.000947s | byte equality observed |
| static_thread_pool.test | 10 | 0.000806s | 0.000784s | 0.000801s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000776s | 0.000772s | 0.000759s | byte equality observed |
| strand.test | 1 | 0.001611s | 0.001626s | 0.001649s | byte equality observed |
| strand_select.test | 1 | 0.001403s | 0.001448s | 0.001374s | byte equality observed |
| streambuf.test | 10 | 0.000862s | 0.000861s | 0.000852s | byte equality observed |
| streambuf_select.test | 10 | 0.000831s | 0.000852s | 0.000822s | byte equality observed |
| thread_pool.test | 10 | 0.001569s | 0.001516s | 0.001540s | byte equality observed |
| thread_pool_select.test | 10 | 0.001576s | 0.001537s | 0.001517s | byte equality observed |
| write.test | 10 | 0.001220s | 0.001166s | 0.001165s | byte equality observed |
| write_at.test | 10 | 0.001313s | 0.001306s | 0.001289s | byte equality observed |
| write_at_select.test | 10 | 0.001312s | 0.001290s | 0.001232s | byte equality observed |
| write_select.test | 10 | 0.001207s | 0.001156s | 0.001143s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
