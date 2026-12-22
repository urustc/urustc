# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.727890 | 3.891290 | 3.315135 | 0.002349 | 0.002486 | 0.002370 |
| any_completion_executor_select.test | RUN | 0.744706 | 3.928020 | 3.431954 | 0.002055 | 0.002058 | 0.002170 |
| any_completion_handler.test | RUN | 0.727514 | 3.563415 | 2.994279 | 0.001608 | 0.001726 | 0.001802 |
| any_completion_handler_select.test | RUN | 0.738404 | 3.677403 | 3.192990 | 0.001638 | 0.002012 | 0.001641 |
| any_io_executor.test | RUN | 0.777774 | 4.202514 | 3.577988 | 0.002100 | 0.002612 | 0.001989 |
| any_io_executor_select.test | RUN | 0.790866 | 4.201388 | 3.700866 | 0.001724 | 0.002515 | 0.002198 |
| append.test | RUN | 0.621089 | 3.392849 | 2.683524 | 0.001383 | 0.001863 | 0.001319 |
| append_select.test | RUN | 0.623810 | 3.434790 | 2.699541 | 0.001692 | 0.001958 | 0.001744 |
| as_tuple.test | RUN | 0.801928 | 4.054701 | 3.799197 | 0.001636 | 0.002019 | 0.001698 |
| as_tuple_select.test | RUN | 0.822011 | 4.043370 | 3.795302 | 0.001141 | 0.001781 | 0.001505 |
| associated_allocator.test | LINK | 0.153033 | 0.329669 | 0.414454 | — | — | — |
| associated_allocator_select.test | LINK | 0.158419 | 0.330375 | 0.399792 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.177435 | 0.365055 | 0.424828 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.178006 | 0.356771 | 0.482626 | — | — | — |
| associated_executor.test | LINK | 0.247573 | 0.629567 | 0.738250 | — | — | — |
| associated_executor_select.test | LINK | 0.250901 | 0.627036 | 0.708912 | — | — | — |
| associated_immediate_executor.test | LINK | 0.224140 | 0.584162 | 0.678095 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.234450 | 0.592456 | 0.629515 | — | — | — |
| associator.test | LINK | 0.122094 | 0.279862 | 0.336590 | — | — | — |
| associator_select.test | LINK | 0.122201 | 0.278501 | 0.326991 | — | — | — |
| awaitable.test | LINK | 0.127197 | 0.275430 | 0.319286 | — | — | — |
| awaitable_select.test | LINK | 0.131215 | 0.280441 | 0.321591 | — | — | — |
| basic_datagram_socket.test | LINK | 0.397366 | 0.873025 | 1.215502 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.404205 | 0.895648 | 1.260882 | — | — | — |
| basic_deadline_timer.test | LINK | 0.475136 | 1.023308 | 1.415226 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.483026 | 1.056343 | 1.423635 | — | — | — |
| basic_file.test | LINK | 0.125768 | 0.271933 | 0.326618 | — | — | — |
| basic_file_select.test | LINK | 0.123266 | 0.274439 | 0.329681 | — | — | — |
| basic_random_access_file.test | LINK | 0.129445 | 0.271745 | 0.322550 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.126411 | 0.271122 | 0.331871 | — | — | — |
| basic_raw_socket.test | LINK | 0.398614 | 0.879027 | 1.247364 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.416646 | 0.899747 | 1.260476 | — | — | — |
| basic_readable_pipe.test | LINK | 0.389830 | 0.845776 | 1.063307 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.421705 | 0.881428 | 1.318803 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.399920 | 0.896340 | 1.270530 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.403748 | 0.912932 | 1.324186 | — | — | — |
| basic_signal_set.test | LINK | 0.363177 | 0.838296 | 1.010406 | — | — | — |
| basic_signal_set_select.test | LINK | 0.385889 | 0.882051 | 1.209627 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.402564 | 0.889478 | 1.241927 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.405252 | 0.899855 | 1.273915 | — | — | — |
| basic_stream_file.test | LINK | 0.124416 | 0.282322 | 0.327887 | — | — | — |
| basic_stream_file_select.test | LINK | 0.126808 | 0.281406 | 0.323051 | — | — | — |
| basic_stream_socket.test | LINK | 0.403691 | 0.882763 | 1.259733 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.403087 | 0.895607 | 1.293384 | — | — | — |
| basic_streambuf.test | LINK | 0.194006 | 0.406479 | 0.511311 | — | — | — |
| basic_streambuf_select.test | LINK | 0.186386 | 0.397214 | 0.510840 | — | — | — |
| basic_waitable_timer.test | LINK | 0.372537 | 0.836012 | 1.164152 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.388675 | 0.876845 | 1.192358 | — | — | — |
| basic_writable_pipe.test | LINK | 0.377532 | 0.862905 | 1.072319 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.414813 | 0.898016 | 1.338770 | — | — | — |
| bind_allocator.test | RUN | 0.670404 | 3.367077 | 2.986531 | 0.002386 | 0.002093 | 0.001864 |
| bind_allocator_select.test | RUN | 0.686653 | 3.402363 | 2.889673 | 0.001626 | 0.001655 | 0.001988 |
| bind_cancellation_slot.test | RUN | 0.687579 | 3.394076 | 2.948675 | 0.001365 | 0.001259 | 0.001220 |
| bind_cancellation_slot_select.test | RUN | 0.687322 | 3.436419 | 2.896790 | 0.001268 | 0.001356 | 0.001153 |
| bind_executor.test | RUN | 0.454314 | 2.355022 | 1.876297 | 0.002053 | 0.002094 | 0.001950 |
| bind_executor_select.test | RUN | 0.465701 | 2.408001 | 1.902241 | 0.001962 | 0.002016 | 0.001821 |
| bind_immediate_executor.test | RUN | 0.338230 | 1.931874 | 1.192762 | 0.001196 | 0.001182 | 0.001085 |
| bind_immediate_executor_select.test | RUN | 0.351897 | 1.908431 | 1.327193 | 0.001144 | 0.001234 | 0.001170 |
| buffer.test | RUN | 0.220623 | 0.798456 | 0.701127 | 0.001130 | 0.001147 | 0.001069 |
| buffer_select.test | RUN | 0.223874 | 0.821005 | 0.710388 | 0.001140 | 0.001189 | 0.001130 |
| buffer_registration.test | LINK | 0.160289 | 0.391577 | 0.418146 | — | — | — |
| buffer_registration_select.test | LINK | 0.161997 | 0.396208 | 0.441776 | — | — | — |
| buffered_read_stream.test | RUN | 0.793706 | 5.221152 | 4.402331 | 0.001573 | 0.002329 | 0.002082 |
| buffered_read_stream_select.test | RUN | 0.820691 | 5.551711 | 4.362159 | 0.001543 | 0.002152 | 0.002158 |
| buffered_stream.test | RUN | 1.316331 | 8.361147 | 7.549690 | 0.002319 | 0.002154 | 0.002022 |
| buffered_stream_select.test | RUN | 1.348378 | 8.328729 | 7.465620 | 0.002158 | 0.002182 | 0.002016 |
| buffered_write_stream.test | RUN | 1.396049 | 7.210082 | 6.523833 | 0.001857 | 0.002288 | 0.002018 |
| buffered_write_stream_select.test | RUN | 1.409215 | 7.305328 | 6.340356 | 0.002178 | 0.002316 | 0.002086 |
| buffers_iterator.test | RUN | 0.336831 | 0.640326 | 0.992667 | 0.001583 | 0.001764 | 0.001510 |
| buffers_iterator_select.test | RUN | 0.338275 | 0.639729 | 0.996878 | 0.001597 | 0.001734 | 0.001650 |
| cancel_after.test | RUN | 1.081038 | 5.529778 | 4.705442 | 0.004306 | 0.004334 | 0.003555 |
| cancel_after_select.test | RUN | 1.070887 | 5.440687 | 4.692556 | 0.003330 | 0.003792 | 0.003388 |
| cancel_at.test | RUN | 1.069605 | 4.876659 | 4.470122 | 0.003143 | 0.003664 | 0.003712 |
| cancel_at_select.test | RUN | 1.089197 | 4.719523 | 4.494408 | 0.004317 | 0.003512 | 0.003875 |
| cancellation_signal.test | LINK | 0.129694 | 0.232342 | 0.262907 | — | — | — |
| cancellation_signal_select.test | LINK | 0.140953 | 0.233660 | 0.291573 | — | — | — |
| cancellation_state.test | LINK | 0.168899 | 0.233501 | 0.271670 | — | — | — |
| cancellation_state_select.test | LINK | 0.167018 | 0.232602 | 0.407172 | — | — | — |
| cancellation_type.test | LINK | 0.128439 | 0.183125 | 0.341321 | — | — | — |
| cancellation_type_select.test | LINK | 0.127381 | 0.188497 | 0.332104 | — | — | — |
| co_composed.test | RUN | 0.126682 | 0.183649 | 0.326364 | 0.001645 | 0.001183 | 0.001452 |
| co_composed_select.test | RUN | 0.133454 | 0.185053 | 0.349645 | 0.001565 | 0.001207 | 0.001520 |
| co_spawn.test | LINK | 0.125014 | 0.183475 | 0.337916 | — | — | — |
| co_spawn_select.test | LINK | 0.123389 | 0.195146 | 0.335324 | — | — | — |
| completion_condition.test | LINK | 0.167148 | 0.298896 | 0.454984 | — | — | — |
| completion_condition_select.test | LINK | 0.163088 | 0.414917 | 0.435874 | — | — | — |
| compose.test | RUN | 0.836015 | 4.303811 | 3.744538 | 0.002212 | 0.002294 | 0.001887 |
| compose_select.test | RUN | 0.860340 | 4.225495 | 3.709509 | 0.001700 | 0.002191 | 0.002034 |
| composed.test | RUN | 0.817340 | 4.263294 | 3.735789 | 0.001932 | 0.001763 | 0.001699 |
| composed_select.test | RUN | 0.805196 | 4.166369 | 3.618752 | 0.001839 | 0.001816 | 0.001837 |
| config.test | RUN | 0.429603 | 2.771321 | 1.704820 | 0.001832 | 0.001790 | 0.001565 |
| config_select.test | RUN | 0.439157 | 2.867688 | 1.772030 | 0.001573 | 0.001913 | 0.001376 |
| connect.test | LINK | 1.504705 | 9.120685 | 7.906750 | — | — | — |
| connect_select.test | LINK | 1.520818 | 9.009219 | 8.064990 | — | — | — |
| connect_pipe.test | RUN | 0.707366 | 3.416723 | 2.896054 | 0.001600 | 0.002055 | 0.001676 |
| connect_pipe_select.test | RUN | 0.730082 | 3.596422 | 3.124819 | 0.001486 | 0.001900 | 0.001798 |
| consign.test | RUN | 0.616371 | 3.340703 | 2.656808 | 0.001758 | 0.001856 | 0.001710 |
| consign_select.test | RUN | 0.615416 | 3.437903 | 2.672208 | 0.001170 | 0.001751 | 0.001631 |
| coroutine.test | LINK | 0.141327 | 0.326617 | 0.364712 | — | — | — |
| coroutine_select.test | LINK | 0.132597 | 0.321433 | 0.387767 | — | — | — |
| deadline_timer.test | RUN | 0.891803 | 4.402444 | 3.831627 | 0.003282 | 0.003406 | 0.003484 |
| deadline_timer_select.test | RUN | 0.881912 | 4.380552 | 3.758654 | 0.003498 | 0.003490 | 0.003127 |
| deferred.test | RUN | 0.138556 | 0.298195 | 0.367981 | 0.001398 | 0.001491 | 0.001583 |
| deferred_select.test | RUN | 0.140226 | 0.298330 | 0.371064 | 0.001625 | 0.001540 | 0.001221 |
| detached.test | LINK | 0.155179 | 0.328590 | 0.408515 | — | — | — |
| detached_select.test | LINK | 0.155338 | 0.331692 | 0.415980 | — | — | — |
| disposition.test | RUN | 0.179985 | 0.794571 | 0.734094 | 0.001103 | 0.001744 | 0.001276 |
| disposition_select.test | RUN | 0.173752 | 0.793958 | 0.733329 | 0.001312 | 0.001729 | 0.001453 |
| error.test | RUN | 0.140202 | 0.756246 | 0.661115 | 0.001249 | 0.001632 | 0.001393 |
| error_select.test | RUN | 0.139860 | 0.774509 | 0.659364 | 0.001241 | 0.001742 | 0.001405 |
| file_base.test | LINK | 0.187626 | 0.625775 | 0.685172 | — | — | — |
| file_base_select.test | LINK | 0.187821 | 0.622027 | 0.652361 | — | — | — |
| fwd_first.test | LINK | 0.401707 | 1.065357 | 1.287721 | — | — | — |
| fwd_last.test | LINK | 0.412758 | 0.891018 | 1.309819 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.147324 | 0.367149 | 0.467268 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.148157 | 0.362189 | 0.470088 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.663054 | 3.454054 | 2.820464 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.665578 | 3.517238 | 2.734867 | — | — | — |
| generic_raw_protocol.test | LINK | 0.666291 | 3.486897 | 2.759351 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.670216 | 3.573620 | 2.770996 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.582093 | 2.937779 | 2.319955 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.588296 | 2.939090 | 2.334443 | — | — | — |
| generic_stream_protocol.test | LINK | 0.624519 | 3.137396 | 2.515296 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.623430 | 3.183654 | 2.468516 | — | — | — |
| high_resolution_timer.test | LINK | 0.249484 | 0.559436 | 0.730044 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.257297 | 0.569672 | 0.734261 | — | — | — |
| immediate.test | LINK | 0.171233 | 0.431115 | 0.451183 | — | — | — |
| immediate_select.test | LINK | 0.173019 | 0.420488 | 0.438925 | — | — | — |
| inline_executor.test | RUN | 0.217574 | 0.670691 | 0.669708 | 0.001159 | 0.001246 | 0.001079 |
| inline_executor_select.test | RUN | 0.211839 | 0.658424 | 0.678287 | 0.001028 | 0.001362 | 0.001101 |
| inline_or_executor.test | RUN | 0.367219 | 2.017758 | 1.350954 | 0.001220 | 0.001226 | 0.001197 |
| inline_or_executor_select.test | RUN | 0.389462 | 2.033960 | 1.488242 | 0.001103 | 0.001257 | 0.001153 |
| io_context.test | RUN | 0.547712 | 3.109699 | 2.374076 | 0.002234 | 0.002307 | 0.002176 |
| io_context_select.test | RUN | 0.564868 | 3.010772 | 2.388811 | 0.002108 | 0.002240 | 0.001986 |
| io_context_strand.test | RUN | 0.505798 | 2.638428 | 2.088599 | 0.002268 | 0.002307 | 0.002083 |
| io_context_strand_select.test | RUN | 0.518032 | 2.616656 | 2.108309 | 0.002050 | 0.002118 | 0.002221 |
| ip_address.test | LINK | 0.181084 | 0.582250 | 0.565214 | — | — | — |
| ip_address_select.test | LINK | 0.178763 | 0.590398 | 0.581465 | — | — | — |
| ip_address_v4.test | LINK | 0.181860 | 0.625757 | 0.632024 | — | — | — |
| ip_address_v4_select.test | LINK | 0.183818 | 0.611967 | 0.638618 | — | — | — |
| ip_address_v6.test | LINK | 0.233184 | 0.847378 | 0.753365 | — | — | — |
| ip_address_v6_select.test | LINK | 0.235225 | 0.836654 | 0.759865 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.152403 | 0.390521 | 0.486162 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.152990 | 0.385407 | 0.494525 | — | — | — |
| ip_basic_resolver.test | LINK | 0.254059 | 0.596912 | 0.988803 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.258602 | 0.608543 | 1.183787 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.084740 | 0.184685 | 0.340498 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.084816 | 0.180414 | 0.355504 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.154582 | 0.379481 | 0.760216 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.153205 | 0.376387 | 0.772747 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.146244 | 0.365730 | 0.723105 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.148412 | 0.364854 | 0.740901 | — | — | — |
| ip_host_name.test | RUN | 0.158800 | 0.500453 | 0.818915 | 0.001135 | 0.001196 | 0.001745 |
| ip_host_name_select.test | RUN | 0.160428 | 0.500547 | 0.817409 | 0.001081 | 0.001084 | 0.001495 |
| ip_icmp.test | RUN | 0.829496 | 6.696057 | 5.706870 | 0.001155 | 0.001712 | 0.001669 |
| ip_icmp_select.test | RUN | 0.822549 | 7.010496 | 5.625646 | 0.001094 | 0.001771 | 0.001780 |
| ip_multicast.test | RUN | 0.483762 | 3.597941 | 3.118855 | 0.001268 | 0.002100 | 0.001940 |
| ip_multicast_select.test | RUN | 0.493883 | 3.596535 | 3.104623 | 0.001238 | 0.001824 | 0.001835 |
| ip_resolver_query_base.test | LINK | 0.098006 | 0.294519 | 0.349368 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.097800 | 0.301842 | 0.343194 | — | — | — |
| ip_tcp.test | RUN | 1.254157 | 10.647644 | 8.737414 | 0.001556 | 0.002516 | 0.002115 |
| ip_tcp_select.test | RUN | 1.253350 | 11.146056 | 8.540923 | 0.001523 | 0.002382 | 0.002147 |
| ip_udp.test | RUN | 0.918996 | 7.548263 | 5.987922 | 0.001698 | 0.001796 | 0.001726 |
| ip_udp_select.test | RUN | 0.903176 | 7.800747 | 5.844323 | 0.001429 | 0.001973 | 0.001809 |
| ip_unicast.test | RUN | 0.426562 | 3.227001 | 2.712547 | 0.001468 | 0.001680 | 0.001837 |
| ip_unicast_select.test | RUN | 0.431963 | 3.300870 | 2.718093 | 0.001167 | 0.001862 | 0.001720 |
| ip_v6_only.test | RUN | 0.447853 | 3.362942 | 2.845259 | 0.001263 | 0.001924 | 0.001958 |
| ip_v6_only_select.test | RUN | 0.457891 | 3.493072 | 2.835516 | 0.001140 | 0.001690 | 0.001467 |
| is_read_buffered.test | RUN | 0.299817 | 0.986854 | 1.474471 | 0.001152 | 0.001747 | 0.001359 |
| is_read_buffered_select.test | RUN | 0.301755 | 1.014263 | 1.514024 | 0.001115 | 0.001769 | 0.001482 |
| is_write_buffered.test | RUN | 0.301278 | 1.006772 | 1.432823 | 0.001159 | 0.001608 | 0.001369 |
| is_write_buffered_select.test | RUN | 0.308066 | 1.014014 | 1.459857 | 0.001081 | 0.001892 | 0.001348 |
| local_basic_endpoint.test | LINK | 0.146841 | 0.543269 | 0.734089 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.147938 | 0.551039 | 0.745496 | — | — | — |
| local_connect_pair.test | LINK | 0.401029 | 3.302573 | 2.600403 | — | — | — |
| local_connect_pair_select.test | LINK | 0.411432 | 3.192291 | 2.585465 | — | — | — |
| local_datagram_protocol.test | LINK | 0.578737 | 4.297463 | 3.642925 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.612394 | 4.395778 | 3.566262 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.825715 | 4.245410 | 3.641494 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.843852 | 4.237304 | 3.654927 | — | — | — |
| local_stream_protocol.test | LINK | 0.778622 | 4.028390 | 3.429358 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.793941 | 4.079268 | 3.389675 | — | — | — |
| placeholders.test | LINK | 0.139003 | 0.302115 | 0.346214 | — | — | — |
| placeholders_select.test | LINK | 0.135975 | 0.299523 | 0.349531 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.386317 | 0.845333 | 1.090374 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.413001 | 0.907534 | 1.326516 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.395558 | 0.846995 | 1.083365 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.418053 | 0.871659 | 1.307759 | — | — | — |
| posix_descriptor_base.test | LINK | 0.155836 | 0.307916 | 0.359784 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.154681 | 0.311271 | 0.366773 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.792617 | 4.066010 | 3.475978 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.807104 | 4.129441 | 3.497563 | — | — | — |
| prepend.test | RUN | 0.599062 | 3.267908 | 2.727996 | 0.001858 | 0.001856 | 0.001434 |
| prepend_select.test | RUN | 0.611419 | 3.321425 | 2.676218 | 0.001674 | 0.001450 | 0.001748 |
| random_access_file.test | LINK | 0.355361 | 0.754339 | 0.877622 | — | — | — |
| random_access_file_select.test | LINK | 0.365819 | 0.797080 | 1.096321 | — | — | — |
| read.test | RUN | 3.211092 | 21.029312 | 16.047877 | 0.002588 | 0.002399 | 0.002282 |
| read_select.test | RUN | 3.229611 | 21.131605 | 16.032749 | 0.002506 | 0.002240 | 0.002387 |
| read_at.test | RUN | 3.153222 | 28.695563 | 21.466861 | 0.002347 | 0.002821 | 0.002634 |
| read_at_select.test | RUN | 3.161443 | 28.128542 | 21.884064 | 0.002437 | 0.003114 | 0.002637 |
| read_until.test | RUN | 1.384237 | 8.095797 | 5.911085 | 0.001953 | 0.001843 | 0.001671 |
| read_until_select.test | RUN | 1.402213 | 8.190614 | 6.061263 | 0.001818 | 0.001878 | 0.001873 |
| readable_pipe.test | LINK | 0.633466 | 3.354138 | 2.685952 | — | — | — |
| readable_pipe_select.test | LINK | 0.657737 | 3.529799 | 2.817694 | — | — | — |
| recycling_allocator.test | RUN | 0.184281 | 0.478243 | 0.517974 | 0.001489 | 0.001760 | 0.001584 |
| recycling_allocator_select.test | RUN | 0.181625 | 0.473784 | 0.530477 | 0.001321 | 0.001761 | 0.001567 |
| redirect_disposition.test | LINK | 0.872047 | 4.688996 | 4.125236 | — | — | — |
| redirect_disposition_select.test | LINK | 0.896905 | 4.690598 | 4.183809 | — | — | — |
| redirect_error.test | LINK | 0.790594 | 3.906661 | 3.653926 | — | — | — |
| redirect_error_select.test | LINK | 0.806944 | 3.923129 | 3.590291 | — | — | — |
| registered_buffer.test | LINK | 0.183481 | 0.383752 | 0.497841 | — | — | — |
| registered_buffer_select.test | LINK | 0.187595 | 0.388374 | 0.482583 | — | — | — |
| signal_set.test | RUN | 0.607649 | 3.319734 | 2.545222 | 0.001479 | 0.001740 | 0.001560 |
| signal_set_select.test | RUN | 0.644264 | 3.415843 | 2.803223 | 0.001398 | 0.001758 | 0.001816 |
| signal_set_base.test | LINK | 0.147577 | 0.299804 | 0.350257 | — | — | — |
| signal_set_base_select.test | LINK | 0.149254 | 0.306650 | 0.347988 | — | — | — |
| socket_base.test | RUN | 0.826305 | 4.872178 | 3.928101 | 0.001812 | 0.001944 | 0.001590 |
| socket_base_select.test | RUN | 0.842694 | 4.721644 | 3.861345 | 0.001600 | 0.001932 | 0.001466 |
| spawn.test | RUN | 1.355208 | 8.086659 | 6.787950 | 0.001600 | 0.001946 | 0.002072 |
| spawn_select.test | RUN | 1.350271 | 8.014633 | 6.845955 | 0.001888 | 0.002070 | 0.002006 |
| static_thread_pool.test | RUN | 0.336536 | 0.736762 | 0.863849 | 0.001673 | 0.001546 | 0.001855 |
| static_thread_pool_select.test | RUN | 0.351572 | 0.771444 | 1.117616 | 0.001488 | 0.001696 | 0.001572 |
| steady_timer.test | LINK | 0.372582 | 0.817460 | 1.228640 | — | — | — |
| steady_timer_select.test | LINK | 0.390862 | 0.839415 | 1.287519 | — | — | — |
| strand.test | RUN | 0.849124 | 4.500104 | 4.005425 | 0.002298 | 0.002676 | 0.002626 |
| strand_select.test | RUN | 0.864274 | 4.414600 | 4.061919 | 0.002326 | 0.002436 | 0.001966 |
| stream_file.test | LINK | 0.351731 | 0.765138 | 0.932279 | — | — | — |
| stream_file_select.test | LINK | 0.365929 | 0.815517 | 1.140426 | — | — | — |
| streambuf.test | RUN | 0.215604 | 0.598756 | 0.610771 | 0.001064 | 0.001272 | 0.001543 |
| streambuf_select.test | RUN | 0.158960 | 0.455691 | 0.573535 | 0.001140 | 0.001176 | 0.001120 |
| system_timer.test | LINK | 0.553147 | 2.896828 | 2.415715 | — | — | — |
| system_timer_select.test | LINK | 0.545461 | 2.817192 | 2.343578 | — | — | — |
| system_context.test | LINK | 0.225388 | 0.488277 | 0.539117 | — | — | — |
| system_context_select.test | LINK | 0.241342 | 0.512801 | 0.680487 | — | — | — |
| system_executor.test | LINK | 0.311175 | 1.628599 | 1.102986 | — | — | — |
| system_executor_select.test | LINK | 0.324956 | 1.573920 | 1.274014 | — | — | — |
| this_coro.test | LINK | 0.086237 | 0.186487 | 0.212862 | — | — | — |
| this_coro_select.test | LINK | 0.086183 | 0.183864 | 0.230624 | — | — | — |
| thread_pool.test | RUN | 0.376289 | 2.071660 | 1.414980 | 0.002416 | 0.002277 | 0.002279 |
| thread_pool_select.test | RUN | 0.377755 | 2.260794 | 1.550918 | 0.002425 | 0.002502 | 0.002263 |
| time_traits.test | LINK | 0.198423 | 0.569763 | 0.428598 | — | — | — |
| time_traits_select.test | LINK | 0.193613 | 0.562824 | 0.437626 | — | — | — |
| ts_buffer.test | LINK | 0.189157 | 0.636042 | 0.459701 | — | — | — |
| ts_buffer_select.test | LINK | 0.186526 | 0.634381 | 0.467510 | — | — | — |
| ts_executor.test | LINK | 0.266057 | 0.901380 | 1.107364 | — | — | — |
| ts_executor_select.test | LINK | 0.281603 | 0.935898 | 1.382349 | — | — | — |
| ts_internet.test | LINK | 0.291870 | 0.981423 | 1.320542 | — | — | — |
| ts_internet_select.test | LINK | 0.298475 | 0.998307 | 1.442342 | — | — | — |
| ts_io_context.test | LINK | 0.237000 | 0.747015 | 0.876306 | — | — | — |
| ts_io_context_select.test | LINK | 0.248288 | 0.776436 | 1.100323 | — | — | — |
| ts_net.test | LINK | 0.347921 | 1.181383 | 1.727738 | — | — | — |
| ts_net_select.test | LINK | 0.364869 | 1.202367 | 1.786969 | — | — | — |
| ts_netfwd.test | LINK | 0.352560 | 1.164713 | 1.764872 | — | — | — |
| ts_netfwd_select.test | LINK | 0.365787 | 1.217006 | 1.816024 | — | — | — |
| ts_socket.test | LINK | 0.288368 | 0.915971 | 1.333532 | — | — | — |
| ts_socket_select.test | LINK | 0.297583 | 0.934181 | 1.361994 | — | — | — |
| ts_timer.test | LINK | 0.255510 | 0.814639 | 1.173246 | — | — | — |
| ts_timer_select.test | LINK | 0.262924 | 0.835196 | 1.197559 | — | — | — |
| use_awaitable.test | LINK | 0.085140 | 0.271207 | 0.328677 | — | — | — |
| use_awaitable_select.test | LINK | 0.087788 | 0.269174 | 0.331146 | — | — | — |
| wait_traits.test | LINK | 0.085488 | 0.271302 | 0.331869 | — | — | — |
| wait_traits_select.test | LINK | 0.087198 | 0.271263 | 0.323510 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.085101 | 0.270589 | 0.334595 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.086018 | 0.271538 | 0.328388 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.086244 | 0.265266 | 0.328180 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.084898 | 0.263908 | 0.327882 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.085526 | 0.271260 | 0.337061 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.084767 | 0.275424 | 0.332983 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.085219 | 0.268223 | 0.325425 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.087919 | 0.272024 | 0.330335 | — | — | — |
| windows_object_handle.test | LINK | 0.247287 | 0.755769 | 0.882787 | — | — | — |
| windows_object_handle_select.test | LINK | 0.252749 | 0.800066 | 1.090843 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.312378 | 0.779929 | 0.962152 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.390024 | 0.838071 | 1.190476 | — | — | — |
| windows_random_access_handle.test | LINK | 0.352329 | 0.756969 | 0.869747 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.361130 | 0.785522 | 1.102526 | — | — | — |
| windows_stream_handle.test | LINK | 0.360148 | 0.755893 | 0.878120 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.372377 | 0.805938 | 1.116269 | — | — | — |
| writable_pipe.test | LINK | 0.651122 | 3.303907 | 2.826325 | — | — | — |
| writable_pipe_select.test | LINK | 0.670996 | 3.461587 | 2.985300 | — | — | — |
| write.test | RUN | 3.116489 | 17.405829 | 15.850726 | 0.002921 | 0.002161 | 0.002321 |
| write_select.test | RUN | 3.150966 | 17.694900 | 16.008869 | 0.003207 | 0.002531 | 0.002323 |
| write_at.test | RUN | 3.115622 | 23.971375 | 19.758578 | 0.002558 | 0.002515 | 0.002564 |
| write_at_select.test | RUN | 3.134445 | 23.450096 | 20.028195 | 0.002436 | 0.002495 | 0.002337 |
| any_executor.test | RUN | 1.063588 | 7.955323 | 6.709492 | 0.002402 | 0.002312 | 0.002406 |
| blocking.test | RUN | 1.836016 | 10.014090 | 13.072532 | 0.004140 | 0.004172 | 0.004306 |
| blocking_adaptation.test | RUN | 0.897595 | 4.332420 | 5.771479 | 0.002674 | 0.002412 | 0.002552 |
| context_as.test | RUN | 0.521525 | 2.999220 | 1.969419 | 0.001743 | 0.001924 | 0.001919 |
| executor.test | RUN | 0.132958 | 0.292279 | 0.346232 | 0.001388 | 0.001715 | 0.001642 |
| inline_exception_handling.test | RUN | 1.862703 | 9.497558 | 12.292331 | 0.003850 | 0.002832 | 0.002868 |
| invocable_archetype.test | RUN | 0.125410 | 0.276575 | 0.326794 | 0.001594 | 0.001645 | 0.001530 |
| mapping.test | RUN | 1.742233 | 9.475379 | 12.821513 | 0.002950 | 0.002977 | 0.002961 |
| outstanding_work.test | RUN | 0.865014 | 3.934404 | 5.425496 | 0.002687 | 0.002477 | 0.002560 |
| prefer_only.test | RUN | 0.291917 | 1.620919 | 1.232198 | 0.001726 | 0.001626 | 0.001576 |
| relationship.test | RUN | 0.677278 | 3.578826 | 5.294886 | 0.001880 | 0.001858 | 0.001816 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.980×, 0.999× | 0.991× |
| clang | 1.003× | 0.999×, 1.006× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001374s | 0.001356s | 0.001453s | byte equality observed |
| any_completion_executor_select.test | 9 | 0.001353s | 0.001360s | 0.001392s | byte equality observed |
| any_completion_handler.test | 8 | 0.001113s | 0.001092s | 0.001130s | byte equality observed |
| any_completion_handler_select.test | 8 | 0.001117s | 0.001033s | 0.001134s | byte equality observed |
| any_io_executor.test | 5 | 0.001349s | 0.001309s | 0.001409s | byte equality observed |
| any_io_executor_select.test | 5 | 0.001350s | 0.001294s | 0.001322s | byte equality observed |
| append.test | 10 | 0.001054s | 0.001043s | 0.001064s | byte equality observed |
| append_select.test | 10 | 0.001030s | 0.001008s | 0.001026s | byte equality observed |
| as_tuple.test | 10 | 0.001118s | 0.001100s | 0.001125s | byte equality observed |
| as_tuple_select.test | 10 | 0.001031s | 0.001011s | 0.001069s | byte equality observed |
| bind_allocator.test | 1 | 0.001524s | 0.001506s | 0.001578s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001226s | 0.001129s | 0.001412s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001027s | 0.001036s | 0.001020s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000909s | 0.000919s | 0.000907s | byte equality observed |
| bind_executor.test | 1 | 0.001572s | 0.001538s | 0.001601s | byte equality observed |
| bind_executor_select.test | 1 | 0.001880s | 0.001826s | 0.001932s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001034s | 0.001032s | 0.001011s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000971s | 0.000982s | 0.000985s | byte equality observed |
| buffer.test | 10 | 0.000916s | 0.000932s | 0.000920s | byte equality observed |
| buffer_select.test | 10 | 0.000921s | 0.000913s | 0.000916s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001162s | 0.001157s | 0.001165s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001111s | 0.001145s | 0.001160s | byte equality observed |
| buffered_stream.test | 10 | 0.001134s | 0.001123s | 0.001095s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001144s | 0.001100s | 0.001101s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001123s | 0.001138s | 0.001111s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001131s | 0.001103s | 0.001107s | byte equality observed |
| buffers_iterator.test | 10 | 0.000886s | 0.000896s | 0.000886s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000883s | 0.000863s | 0.000852s | byte equality observed |
| cancel_after.test | 1 | 0.002678s | 0.002841s | 0.003128s | byte equality observed |
| cancel_after_select.test | 1 | 0.002674s | 0.002235s | 0.002779s | byte equality observed |
| cancel_at.test | 1 | 0.003208s | 0.003049s | 0.003411s | byte equality observed |
| cancel_at_select.test | 1 | 0.003272s | 0.003030s | 0.003364s | byte equality observed |
| co_composed.test | 10 | 0.000975s | 0.000991s | 0.000986s | byte equality observed |
| co_composed_select.test | 10 | 0.000877s | 0.000899s | 0.000931s | byte equality observed |
| compose.test | 1 | 0.001571s | 0.001513s | 0.001658s | byte equality observed |
| compose_select.test | 1 | 0.001283s | 0.001261s | 0.001347s | byte equality observed |
| composed.test | 1 | 0.001948s | 0.001857s | 0.001920s | byte equality observed |
| composed_select.test | 1 | 0.001641s | 0.001554s | 0.001600s | byte equality observed |
| config.test | 10 | 0.001035s | 0.001054s | 0.001020s | byte equality observed |
| config_select.test | 10 | 0.001006s | 0.000980s | 0.001000s | byte equality observed |
| connect_pipe.test | 10 | 0.000984s | 0.000991s | 0.000987s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000973s | 0.000996s | 0.000976s | byte equality observed |
| consign.test | 10 | 0.000962s | 0.000984s | 0.000949s | byte equality observed |
| consign_select.test | 10 | 0.000916s | 0.000931s | 0.000935s | byte equality observed |
| deadline_timer.test | 1 | 0.002256s | 0.002268s | 0.002412s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002110s | 0.002074s | 0.002122s | byte equality observed |
| deferred.test | 10 | 0.000949s | 0.000944s | 0.000940s | byte equality observed |
| deferred_select.test | 10 | 0.000826s | 0.000819s | 0.000834s | byte equality observed |
| disposition.test | 10 | 0.000881s | 0.000880s | 0.000888s | byte equality observed |
| disposition_select.test | 10 | 0.000874s | 0.000882s | 0.000895s | byte equality observed |
| error.test | 10 | 0.000859s | 0.000863s | 0.000850s | byte equality observed |
| error_select.test | 10 | 0.000857s | 0.000861s | 0.000851s | byte equality observed |
| inline_executor.test | 10 | 0.000854s | 0.000862s | 0.000877s | byte equality observed |
| inline_executor_select.test | 10 | 0.000873s | 0.000859s | 0.000851s | byte equality observed |
| inline_or_executor.test | 10 | 0.000887s | 0.000868s | 0.000860s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000876s | 0.000859s | 0.000862s | byte equality observed |
| io_context.test | 1 | 0.001878s | 0.001835s | 0.001933s | byte equality observed |
| io_context_select.test | 1 | 0.002319s | 0.002312s | 0.002306s | byte equality observed |
| io_context_strand.test | 1 | 0.002309s | 0.002322s | 0.002283s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002036s | 0.001955s | 0.002051s | byte equality observed |
| ip_host_name.test | 10 | 0.000954s | 0.000954s | 0.000945s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000848s | 0.000848s | 0.000842s | byte equality observed |
| ip_icmp.test | 10 | 0.000886s | 0.000882s | 0.000846s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000862s | 0.000875s | 0.000839s | byte equality observed |
| ip_multicast.test | 10 | 0.000941s | 0.000946s | 0.000932s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000920s | 0.000922s | 0.000929s | byte equality observed |
| ip_tcp.test | 10 | 0.001177s | 0.001186s | 0.001174s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001134s | 0.001124s | 0.001109s | byte equality observed |
| ip_udp.test | 10 | 0.000961s | 0.000948s | 0.000944s | byte equality observed |
| ip_udp_select.test | 10 | 0.000944s | 0.000946s | 0.000953s | byte equality observed |
| ip_unicast.test | 10 | 0.000904s | 0.000938s | 0.000905s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000899s | 0.000962s | 0.000892s | byte equality observed |
| ip_v6_only.test | 10 | 0.000919s | 0.001017s | 0.000898s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000894s | 0.000944s | 0.000895s | byte equality observed |
| is_read_buffered.test | 10 | 0.000842s | 0.000903s | 0.000828s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000844s | 0.000863s | 0.000827s | byte equality observed |
| is_write_buffered.test | 10 | 0.000880s | 0.000902s | 0.000832s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000906s | 0.000870s | 0.000833s | byte equality observed |
| prepend.test | 10 | 0.000977s | 0.000953s | 0.000900s | byte equality observed |
| prepend_select.test | 10 | 0.000958s | 0.000919s | 0.000896s | byte equality observed |
| read.test | 10 | 0.001342s | 0.001279s | 0.001282s | byte equality observed |
| read_at.test | 10 | 0.001561s | 0.001635s | 0.001564s | byte equality observed |
| read_at_select.test | 10 | 0.001565s | 0.001641s | 0.001542s | byte equality observed |
| read_select.test | 10 | 0.001361s | 0.001309s | 0.001270s | byte equality observed |
| read_until.test | 10 | 0.001075s | 0.001073s | 0.001064s | byte equality observed |
| read_until_select.test | 10 | 0.001084s | 0.001051s | 0.001051s | byte equality observed |
| recycling_allocator.test | 10 | 0.000880s | 0.000882s | 0.000908s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000907s | 0.000897s | 0.000894s | byte equality observed |
| signal_set.test | 10 | 0.000911s | 0.000927s | 0.000907s | byte equality observed |
| signal_set_select.test | 10 | 0.000928s | 0.000931s | 0.000904s | byte equality observed |
| socket_base.test | 10 | 0.000995s | 0.000997s | 0.001034s | byte equality observed |
| socket_base_select.test | 10 | 0.000983s | 0.000980s | 0.000961s | byte equality observed |
| spawn.test | 10 | 0.001102s | 0.001088s | 0.001119s | byte equality observed |
| spawn_select.test | 10 | 0.001079s | 0.001080s | 0.001065s | byte equality observed |
| static_thread_pool.test | 10 | 0.000894s | 0.000887s | 0.000871s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000858s | 0.000851s | 0.000887s | byte equality observed |
| strand.test | 1 | 0.001852s | 0.001845s | 0.001998s | byte equality observed |
| strand_select.test | 1 | 0.001564s | 0.001594s | 0.001610s | byte equality observed |
| streambuf.test | 10 | 0.000990s | 0.000987s | 0.000981s | byte equality observed |
| streambuf_select.test | 10 | 0.000969s | 0.000915s | 0.000930s | byte equality observed |
| thread_pool.test | 6 | 0.002116s | 0.002043s | 0.002106s | byte equality observed |
| thread_pool_select.test | 5 | 0.002069s | 0.002090s | 0.002127s | byte equality observed |
| write.test | 10 | 0.001374s | 0.001294s | 0.001320s | byte equality observed |
| write_at.test | 10 | 0.001505s | 0.001458s | 0.001456s | byte equality observed |
| write_at_select.test | 10 | 0.001493s | 0.001412s | 0.001411s | byte equality observed |
| write_select.test | 10 | 0.001362s | 0.001293s | 0.001288s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
