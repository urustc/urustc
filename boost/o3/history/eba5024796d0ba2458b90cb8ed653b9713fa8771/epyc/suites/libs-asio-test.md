# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.998253 | 5.034751 | 5.151894 | 0.003004 | 0.002554 | 0.002770 |
| any_completion_executor_select.test | RUN | 1.008756 | 4.961795 | 5.706631 | 0.002766 | 0.002524 | 0.002443 |
| any_completion_handler.test | RUN | 0.997210 | 4.546187 | 4.739042 | 0.002232 | 0.002194 | 0.002228 |
| any_completion_handler_select.test | RUN | 0.992072 | 4.629102 | 5.163364 | 0.002282 | 0.002312 | 0.001744 |
| any_io_executor.test | RUN | 1.021686 | 5.337611 | 5.725399 | 0.002436 | 0.002733 | 0.002918 |
| any_io_executor_select.test | RUN | 1.026635 | 5.297021 | 5.961942 | 0.002524 | 0.002983 | 0.002559 |
| append.test | RUN | 0.837215 | 4.268102 | 4.375426 | 0.001826 | 0.002254 | 0.001953 |
| append_select.test | RUN | 0.827055 | 4.342830 | 4.335911 | 0.001794 | 0.002216 | 0.001653 |
| as_tuple.test | RUN | 1.055095 | 5.029204 | 5.870326 | 0.002113 | 0.002118 | 0.002339 |
| as_tuple_select.test | RUN | 1.072798 | 4.995266 | 6.021943 | 0.001966 | 0.002250 | 0.002218 |
| associated_allocator.test | LINK | 0.233812 | 0.481427 | 0.745686 | — | — | — |
| associated_allocator_select.test | LINK | 0.239885 | 0.482281 | 0.734728 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.252547 | 0.526090 | 0.799074 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.258915 | 0.508631 | 0.807909 | — | — | — |
| associated_executor.test | LINK | 0.374033 | 0.855951 | 1.278220 | — | — | — |
| associated_executor_select.test | LINK | 0.371952 | 0.859277 | 1.254993 | — | — | — |
| associated_immediate_executor.test | LINK | 0.342993 | 0.792056 | 1.086788 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.343143 | 0.806388 | 1.125330 | — | — | — |
| associator.test | LINK | 0.188705 | 0.398242 | 0.579636 | — | — | — |
| associator_select.test | LINK | 0.188823 | 0.382277 | 0.581380 | — | — | — |
| awaitable.test | LINK | 0.186830 | 0.376267 | 0.571321 | — | — | — |
| awaitable_select.test | LINK | 0.190620 | 0.381471 | 0.542789 | — | — | — |
| basic_datagram_socket.test | LINK | 0.566636 | 1.200454 | 2.296427 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.576590 | 1.237482 | 2.322955 | — | — | — |
| basic_deadline_timer.test | LINK | 0.680364 | 1.437053 | 2.652405 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.692868 | 1.466929 | 2.611670 | — | — | — |
| basic_file.test | LINK | 0.194901 | 0.402681 | 0.587119 | — | — | — |
| basic_file_select.test | LINK | 0.196287 | 0.386173 | 0.559300 | — | — | — |
| basic_random_access_file.test | LINK | 0.187353 | 0.381647 | 0.565200 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.186966 | 0.378024 | 0.590468 | — | — | — |
| basic_raw_socket.test | LINK | 0.567037 | 1.206950 | 2.315260 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.585774 | 1.251610 | 2.368333 | — | — | — |
| basic_readable_pipe.test | LINK | 0.554408 | 1.179207 | 1.966911 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.590839 | 1.243892 | 2.454333 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.568064 | 1.235654 | 2.342019 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.582506 | 1.269992 | 2.376233 | — | — | — |
| basic_signal_set.test | LINK | 0.535627 | 1.121620 | 1.755318 | — | — | — |
| basic_signal_set_select.test | LINK | 0.561517 | 1.215935 | 2.204453 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.570779 | 1.199590 | 2.261505 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.594000 | 1.234269 | 2.320623 | — | — | — |
| basic_stream_file.test | LINK | 0.187795 | 0.405442 | 0.611010 | — | — | — |
| basic_stream_file_select.test | LINK | 0.188153 | 0.411910 | 0.612646 | — | — | — |
| basic_stream_socket.test | LINK | 0.559294 | 1.206622 | 2.300128 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.568785 | 1.240844 | 2.362861 | — | — | — |
| basic_streambuf.test | LINK | 0.286896 | 0.581522 | 0.901053 | — | — | — |
| basic_streambuf_select.test | LINK | 0.294784 | 0.585762 | 0.924080 | — | — | — |
| basic_waitable_timer.test | LINK | 0.531976 | 1.141906 | 2.155764 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.546552 | 1.179897 | 2.221324 | — | — | — |
| basic_writable_pipe.test | LINK | 0.565917 | 1.155413 | 1.950569 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.587232 | 1.251282 | 2.450851 | — | — | — |
| bind_allocator.test | RUN | 0.903147 | 4.243004 | 4.758927 | 0.002445 | 0.002520 | 0.002542 |
| bind_allocator_select.test | RUN | 0.922431 | 4.340207 | 4.710430 | 0.001780 | 0.002094 | 0.001994 |
| bind_cancellation_slot.test | RUN | 0.906237 | 4.323565 | 4.801514 | 0.001644 | 0.001571 | 0.001578 |
| bind_cancellation_slot_select.test | RUN | 0.937280 | 4.286494 | 4.496002 | 0.001484 | 0.001586 | 0.001560 |
| bind_executor.test | RUN | 0.555635 | 2.837792 | 2.854327 | 0.002596 | 0.002681 | 0.002887 |
| bind_executor_select.test | RUN | 0.557409 | 3.163688 | 3.163871 | 0.001851 | 0.002556 | 0.002656 |
| bind_immediate_executor.test | RUN | 0.421813 | 2.650777 | 1.973758 | 0.001553 | 0.001515 | 0.001492 |
| bind_immediate_executor_select.test | RUN | 0.430555 | 2.375841 | 2.321825 | 0.001429 | 0.001490 | 0.001472 |
| buffer.test | RUN | 0.284417 | 1.002136 | 1.136815 | 0.001572 | 0.001456 | 0.001499 |
| buffer_select.test | RUN | 0.283807 | 1.014285 | 1.143067 | 0.001395 | 0.001464 | 0.001506 |
| buffer_registration.test | LINK | 0.210973 | 0.558733 | 0.651274 | — | — | — |
| buffer_registration_select.test | LINK | 0.208397 | 0.516522 | 0.680413 | — | — | — |
| buffered_read_stream.test | RUN | 0.934186 | 6.802356 | 6.885037 | 0.002000 | 0.002613 | 0.002682 |
| buffered_read_stream_select.test | RUN | 0.945946 | 6.868300 | 7.602490 | 0.001826 | 0.002458 | 0.002781 |
| buffered_stream.test | RUN | 1.841746 | 9.768777 | 11.426195 | 0.002710 | 0.002497 | 0.002616 |
| buffered_stream_select.test | RUN | 1.860151 | 10.146158 | 10.937126 | 0.002372 | 0.002666 | 0.002332 |
| buffered_write_stream.test | RUN | 1.754265 | 8.786566 | 9.912678 | 0.002533 | 0.002586 | 0.002754 |
| buffered_write_stream_select.test | RUN | 1.779268 | 8.856192 | 9.374132 | 0.002478 | 0.002544 | 0.002774 |
| buffers_iterator.test | RUN | 0.469258 | 0.841778 | 1.643332 | 0.002127 | 0.001985 | 0.002106 |
| buffers_iterator_select.test | RUN | 0.473488 | 0.876943 | 1.724262 | 0.001951 | 0.001941 | 0.001946 |
| cancel_after.test | RUN | 1.342947 | 6.816663 | 7.196577 | 0.003900 | 0.004169 | 0.004378 |
| cancel_after_select.test | RUN | 1.368737 | 6.484469 | 7.309446 | 0.003834 | 0.003530 | 0.004242 |
| cancel_at.test | RUN | 1.238447 | 5.644334 | 6.488032 | 0.003403 | 0.003672 | 0.003697 |
| cancel_at_select.test | RUN | 1.253811 | 5.573153 | 6.026879 | 0.003348 | 0.003296 | 0.003444 |
| cancellation_signal.test | LINK | 0.152397 | 0.303295 | 0.416601 | — | — | — |
| cancellation_signal_select.test | LINK | 0.156718 | 0.311299 | 0.443320 | — | — | — |
| cancellation_state.test | LINK | 0.233417 | 0.313562 | 0.430096 | — | — | — |
| cancellation_state_select.test | LINK | 0.253599 | 0.310983 | 0.438951 | — | — | — |
| cancellation_type.test | LINK | 0.201386 | 0.247530 | 0.345052 | — | — | — |
| cancellation_type_select.test | LINK | 0.198120 | 0.251252 | 0.598796 | — | — | — |
| co_composed.test | RUN | 0.197510 | 0.247232 | 0.600890 | 0.001879 | 0.001452 | 0.001810 |
| co_composed_select.test | RUN | 0.189704 | 0.250310 | 0.451815 | 0.001692 | 0.001438 | 0.001872 |
| co_spawn.test | LINK | 0.189546 | 0.245753 | 0.561812 | — | — | — |
| co_spawn_select.test | LINK | 0.198678 | 0.248441 | 0.558824 | — | — | — |
| completion_condition.test | LINK | 0.246563 | 0.371996 | 0.803650 | — | — | — |
| completion_condition_select.test | LINK | 0.244482 | 0.373712 | 0.815770 | — | — | — |
| compose.test | RUN | 1.109845 | 5.255687 | 5.901661 | 0.002446 | 0.002486 | 0.002580 |
| compose_select.test | RUN | 1.139684 | 5.240387 | 5.818829 | 0.002485 | 0.002378 | 0.001926 |
| composed.test | RUN | 1.043471 | 5.296736 | 5.841281 | 0.002206 | 0.002107 | 0.002030 |
| composed_select.test | RUN | 1.067011 | 5.271265 | 5.817325 | 0.001893 | 0.001790 | 0.002481 |
| config.test | RUN | 0.493161 | 3.523446 | 2.443979 | 0.002042 | 0.002113 | 0.002220 |
| config_select.test | RUN | 0.572566 | 3.688797 | 3.151345 | 0.002200 | 0.002139 | 0.002120 |
| connect.test | LINK | 1.892025 | 11.102658 | 12.462365 | — | — | — |
| connect_select.test | LINK | 1.937641 | 11.101916 | 12.329950 | — | — | — |
| connect_pipe.test | RUN | 0.980176 | 4.293047 | 4.681555 | 0.002137 | 0.002195 | 0.002072 |
| connect_pipe_select.test | RUN | 0.991135 | 4.482789 | 5.057165 | 0.002059 | 0.002321 | 0.002220 |
| consign.test | RUN | 0.802392 | 4.167386 | 4.172638 | 0.002143 | 0.002222 | 0.002014 |
| consign_select.test | RUN | 0.832043 | 4.308700 | 4.091894 | 0.002118 | 0.002201 | 0.002124 |
| coroutine.test | LINK | 0.216857 | 0.451728 | 0.625644 | — | — | — |
| coroutine_select.test | LINK | 0.210012 | 0.462899 | 0.617357 | — | — | — |
| deadline_timer.test | RUN | 1.195881 | 5.457985 | 5.977426 | 0.003595 | 0.003679 | 0.003768 |
| deadline_timer_select.test | RUN | 1.215471 | 5.430459 | 5.950439 | 0.003079 | 0.003386 | 0.003748 |
| deferred.test | RUN | 0.215043 | 0.439190 | 0.648480 | 0.001825 | 0.002018 | 0.001992 |
| deferred_select.test | RUN | 0.225974 | 0.434804 | 0.665056 | 0.001938 | 0.001961 | 0.001989 |
| detached.test | LINK | 0.257097 | 0.481725 | 0.744025 | — | — | — |
| detached_select.test | LINK | 0.245228 | 0.489216 | 0.732283 | — | — | — |
| disposition.test | RUN | 0.291161 | 1.097054 | 1.265463 | 0.001501 | 0.002121 | 0.002120 |
| disposition_select.test | RUN | 0.239861 | 1.089803 | 1.281085 | 0.001622 | 0.002101 | 0.002168 |
| error.test | RUN | 0.184678 | 1.037308 | 1.140817 | 0.001464 | 0.002120 | 0.002048 |
| error_select.test | RUN | 0.187173 | 1.037194 | 1.118696 | 0.002048 | 0.002067 | 0.001978 |
| file_base.test | LINK | 0.236933 | 0.873753 | 1.083973 | — | — | — |
| file_base_select.test | LINK | 0.237136 | 0.699974 | 0.984172 | — | — | — |
| fwd_first.test | LINK | 0.529351 | 1.183445 | 2.097732 | — | — | — |
| fwd_last.test | LINK | 0.536822 | 1.202141 | 2.085141 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.208175 | 0.481802 | 0.764468 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.205306 | 0.487638 | 0.735994 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.806205 | 4.039456 | 3.846416 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.801188 | 4.235370 | 3.761544 | — | — | — |
| generic_raw_protocol.test | LINK | 0.811035 | 4.127308 | 3.887534 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.801747 | 4.309335 | 3.807544 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.694778 | 3.486881 | 3.266790 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.686121 | 3.594272 | 3.280683 | — | — | — |
| generic_stream_protocol.test | LINK | 0.734794 | 3.796407 | 3.541961 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.726115 | 3.887277 | 3.517984 | — | — | — |
| high_resolution_timer.test | LINK | 0.327861 | 0.725511 | 1.177503 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.332685 | 0.747247 | 1.201154 | — | — | — |
| immediate.test | LINK | 0.228823 | 0.559771 | 0.726418 | — | — | — |
| immediate_select.test | LINK | 0.230994 | 0.566848 | 0.723971 | — | — | — |
| inline_executor.test | RUN | 0.281516 | 0.851002 | 1.069841 | 0.001433 | 0.001575 | 0.001685 |
| inline_executor_select.test | RUN | 0.280537 | 0.870184 | 1.082202 | 0.001454 | 0.001574 | 0.001384 |
| inline_or_executor.test | RUN | 0.459433 | 2.485116 | 1.989353 | 0.001468 | 0.001589 | 0.001538 |
| inline_or_executor_select.test | RUN | 0.473927 | 2.576005 | 2.240943 | 0.001462 | 0.001586 | 0.001421 |
| io_context.test | RUN | 0.654673 | 3.689473 | 3.484349 | 0.002340 | 0.002586 | 0.002680 |
| io_context_select.test | RUN | 0.674806 | 3.733369 | 3.503942 | 0.002217 | 0.002742 | 0.002523 |
| io_context_strand.test | RUN | 0.609891 | 4.402704 | 3.974939 | 0.002392 | 0.002802 | 0.002874 |
| io_context_strand_select.test | RUN | 0.623335 | 3.961628 | 3.967585 | 0.002335 | 0.003056 | 0.002774 |
| ip_address.test | LINK | 0.233484 | 1.222589 | 1.700525 | — | — | — |
| ip_address_select.test | LINK | 0.242052 | 1.203746 | 1.703978 | — | — | — |
| ip_address_v4.test | LINK | 0.238849 | 1.273797 | 1.273607 | — | — | — |
| ip_address_v4_select.test | LINK | 0.241952 | 1.231774 | 1.185259 | — | — | — |
| ip_address_v6.test | LINK | 0.304339 | 1.218602 | 1.215001 | — | — | — |
| ip_address_v6_select.test | LINK | 0.303784 | 1.052971 | 1.221602 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.207296 | 0.518594 | 0.819957 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.208867 | 0.523325 | 0.811826 | — | — | — |
| ip_basic_resolver.test | LINK | 0.336165 | 0.775041 | 1.190683 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.348854 | 0.795966 | 1.240895 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.116410 | 0.249072 | 0.345727 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.117419 | 0.255123 | 0.344588 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.205488 | 0.512761 | 0.794108 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.209977 | 0.515140 | 0.792125 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.202781 | 0.490095 | 0.759112 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.206194 | 0.495236 | 0.765737 | — | — | — |
| ip_host_name.test | RUN | 0.211406 | 0.657603 | 0.834125 | 0.001476 | 0.001473 | 0.001447 |
| ip_host_name_select.test | RUN | 0.216226 | 0.659832 | 0.848864 | 0.001475 | 0.001600 | 0.002019 |
| ip_icmp.test | RUN | 0.975574 | 7.639110 | 8.326178 | 0.001448 | 0.002304 | 0.001832 |
| ip_icmp_select.test | RUN | 0.956250 | 7.956507 | 8.229008 | 0.001501 | 0.002092 | 0.001520 |
| ip_multicast.test | RUN | 0.579902 | 4.579582 | 5.084428 | 0.001571 | 0.002200 | 0.002166 |
| ip_multicast_select.test | RUN | 0.586441 | 4.532487 | 5.035799 | 0.001602 | 0.002191 | 0.002127 |
| ip_resolver_query_base.test | LINK | 0.140402 | 0.438300 | 0.625147 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.140072 | 0.431714 | 0.613580 | — | — | — |
| ip_tcp.test | RUN | 1.416501 | 13.020870 | 12.585146 | 0.002040 | 0.003117 | 0.003246 |
| ip_tcp_select.test | RUN | 1.440467 | 13.581080 | 12.284251 | 0.002014 | 0.003187 | 0.002623 |
| ip_udp.test | RUN | 1.030621 | 9.393762 | 8.920794 | 0.001710 | 0.002410 | 0.002256 |
| ip_udp_select.test | RUN | 1.021713 | 9.559111 | 8.627619 | 0.001598 | 0.002191 | 0.002266 |
| ip_unicast.test | RUN | 0.576241 | 4.143720 | 4.420239 | 0.002085 | 0.002345 | 0.002214 |
| ip_unicast_select.test | RUN | 0.691448 | 4.226701 | 4.424195 | 0.002258 | 0.002224 | 0.002153 |
| ip_v6_only.test | RUN | 0.882962 | 4.380696 | 4.551613 | 0.002230 | 0.002123 | 0.002148 |
| ip_v6_only_select.test | RUN | 0.910466 | 4.540240 | 4.664481 | 0.002077 | 0.002157 | 0.002146 |
| is_read_buffered.test | RUN | 0.668503 | 1.393136 | 2.502995 | 0.001890 | 0.002015 | 0.001976 |
| is_read_buffered_select.test | RUN | 0.644436 | 1.451193 | 2.563692 | 0.001949 | 0.002367 | 0.001961 |
| is_write_buffered.test | RUN | 0.647131 | 1.393894 | 2.594281 | 0.002014 | 0.001578 | 0.002052 |
| is_write_buffered_select.test | RUN | 0.662909 | 1.450739 | 2.673892 | 0.001767 | 0.001974 | 0.002027 |
| local_basic_endpoint.test | LINK | 0.323437 | 0.782690 | 1.412230 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.327720 | 0.797090 | 1.424844 | — | — | — |
| local_connect_pair.test | LINK | 0.828240 | 4.292760 | 4.273248 | — | — | — |
| local_connect_pair_select.test | LINK | 0.834631 | 4.247148 | 4.229136 | — | — | — |
| local_datagram_protocol.test | LINK | 1.092360 | 5.403726 | 5.612013 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.093853 | 5.440656 | 5.610546 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.096852 | 5.336033 | 5.604798 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.097839 | 5.476579 | 5.566351 | — | — | — |
| local_stream_protocol.test | LINK | 1.026687 | 5.072797 | 5.406669 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.043433 | 5.098002 | 5.355742 | — | — | — |
| placeholders.test | LINK | 0.203635 | 0.413241 | 0.634959 | — | — | — |
| placeholders_select.test | LINK | 0.211270 | 0.412205 | 0.621864 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.543807 | 1.167560 | 1.911186 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.572503 | 1.251039 | 2.430237 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.562650 | 1.174287 | 1.916977 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.583619 | 1.255183 | 2.390251 | — | — | — |
| posix_descriptor_base.test | LINK | 0.226370 | 0.461858 | 0.617805 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.225699 | 0.429081 | 0.595200 | — | — | — |
| posix_stream_descriptor.test | LINK | 1.049972 | 5.185281 | 5.252930 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.064574 | 5.265631 | 5.558923 | — | — | — |
| prepend.test | RUN | 0.839021 | 4.287563 | 4.370521 | 0.001943 | 0.002188 | 0.001883 |
| prepend_select.test | RUN | 0.854493 | 4.336378 | 4.280185 | 0.001948 | 0.002088 | 0.002038 |
| random_access_file.test | LINK | 0.497016 | 1.065818 | 1.495665 | — | — | — |
| random_access_file_select.test | LINK | 0.523063 | 1.137443 | 2.006424 | — | — | — |
| read.test | RUN | 4.000659 | 25.855430 | 23.252603 | 0.002808 | 0.002835 | 0.002989 |
| read_select.test | RUN | 4.020060 | 26.028210 | 23.562086 | 0.002857 | 0.003009 | 0.002524 |
| read_at.test | RUN | 3.876865 | 36.686427 | 31.350874 | 0.003595 | 0.003405 | 0.003541 |
| read_at_select.test | RUN | 3.887098 | 36.045778 | 31.942936 | 0.003622 | 0.003582 | 0.003592 |
| read_until.test | RUN | 1.744343 | 10.015484 | 9.011678 | 0.002386 | 0.002324 | 0.002440 |
| read_until_select.test | RUN | 1.778662 | 10.026333 | 9.267203 | 0.002203 | 0.002448 | 0.002226 |
| readable_pipe.test | LINK | 0.861771 | 4.337110 | 4.197657 | — | — | — |
| readable_pipe_select.test | LINK | 0.872277 | 4.557515 | 4.614867 | — | — | — |
| recycling_allocator.test | RUN | 0.270313 | 0.658915 | 0.893200 | 0.001764 | 0.002104 | 0.002021 |
| recycling_allocator_select.test | RUN | 0.271701 | 0.697508 | 0.889018 | 0.001911 | 0.002078 | 0.002004 |
| redirect_disposition.test | LINK | 1.123510 | 6.159475 | 6.500333 | — | — | — |
| redirect_disposition_select.test | LINK | 1.110200 | 6.044220 | 6.432484 | — | — | — |
| redirect_error.test | LINK | 1.007601 | 5.006599 | 5.749420 | — | — | — |
| redirect_error_select.test | LINK | 1.051031 | 4.983067 | 5.696161 | — | — | — |
| registered_buffer.test | LINK | 0.271509 | 0.563276 | 0.846780 | — | — | — |
| registered_buffer_select.test | LINK | 0.272032 | 0.565332 | 0.851966 | — | — | — |
| signal_set.test | RUN | 0.822448 | 4.209066 | 4.011188 | 0.001905 | 0.002166 | 0.002117 |
| signal_set_select.test | RUN | 0.860848 | 4.401448 | 4.491216 | 0.002020 | 0.002170 | 0.002042 |
| signal_set_base.test | LINK | 0.232627 | 0.420553 | 0.645036 | — | — | — |
| signal_set_base_select.test | LINK | 0.249039 | 0.423762 | 0.651840 | — | — | — |
| socket_base.test | RUN | 1.094095 | 6.397057 | 6.281256 | 0.002334 | 0.002489 | 0.002259 |
| socket_base_select.test | RUN | 1.103164 | 6.203639 | 6.243930 | 0.002197 | 0.002370 | 0.002282 |
| spawn.test | RUN | 1.735867 | 9.997249 | 9.853350 | 0.001975 | 0.002312 | 0.002316 |
| spawn_select.test | RUN | 1.773594 | 9.964831 | 9.774805 | 0.002343 | 0.002292 | 0.002332 |
| static_thread_pool.test | RUN | 0.507137 | 1.032960 | 1.526798 | 0.001894 | 0.002073 | 0.002030 |
| static_thread_pool_select.test | RUN | 0.500655 | 1.108317 | 2.053635 | 0.001814 | 0.002046 | 0.001968 |
| steady_timer.test | LINK | 0.540741 | 1.173498 | 2.158098 | — | — | — |
| steady_timer_select.test | LINK | 0.547059 | 1.193656 | 2.225764 | — | — | — |
| strand.test | RUN | 1.122466 | 5.639047 | 6.312912 | 0.002751 | 0.002968 | 0.002984 |
| strand_select.test | RUN | 1.136706 | 5.507671 | 5.826608 | 0.002847 | 0.002388 | 0.002373 |
| stream_file.test | LINK | 0.498041 | 1.060752 | 1.474164 | — | — | — |
| stream_file_select.test | LINK | 0.522268 | 1.107560 | 2.052316 | — | — | — |
| streambuf.test | RUN | 0.241026 | 0.824523 | 1.088078 | 0.001445 | 0.001487 | 0.002112 |
| streambuf_select.test | RUN | 0.194115 | 0.680301 | 1.070576 | 0.001212 | 0.001474 | 0.002101 |
| system_timer.test | LINK | 0.645414 | 3.455745 | 4.053942 | — | — | — |
| system_timer_select.test | LINK | 0.647374 | 3.377871 | 3.528846 | — | — | — |
| system_context.test | LINK | 0.293692 | 0.654847 | 0.846384 | — | — | — |
| system_context_select.test | LINK | 0.304929 | 0.688137 | 1.057277 | — | — | — |
| system_executor.test | LINK | 0.388093 | 2.015997 | 1.540126 | — | — | — |
| system_executor_select.test | LINK | 0.396251 | 1.971745 | 1.800317 | — | — | — |
| this_coro.test | LINK | 0.120054 | 0.251919 | 0.336569 | — | — | — |
| this_coro_select.test | LINK | 0.117789 | 0.252152 | 0.335593 | — | — | — |
| thread_pool.test | RUN | 0.459776 | 3.504533 | 2.734932 | 0.003127 | 0.003635 | 0.003800 |
| thread_pool_select.test | RUN | 0.466194 | 3.614821 | 2.597169 | 0.002975 | 0.003607 | 0.003574 |
| time_traits.test | LINK | 0.252870 | 0.805238 | 1.256944 | — | — | — |
| time_traits_select.test | LINK | 0.253199 | 0.810532 | 1.215687 | — | — | — |
| ts_buffer.test | LINK | 0.252121 | 0.883746 | 1.225770 | — | — | — |
| ts_buffer_select.test | LINK | 0.245243 | 0.896691 | 1.264268 | — | — | — |
| ts_executor.test | LINK | 0.344626 | 1.233374 | 1.950376 | — | — | — |
| ts_executor_select.test | LINK | 0.358283 | 1.319659 | 2.456763 | — | — | — |
| ts_internet.test | LINK | 0.375877 | 1.355159 | 2.516926 | — | — | — |
| ts_internet_select.test | LINK | 0.384146 | 1.405177 | 2.670488 | — | — | — |
| ts_io_context.test | LINK | 0.302727 | 1.028048 | 1.474493 | — | — | — |
| ts_io_context_select.test | LINK | 0.320309 | 1.118450 | 2.059582 | — | — | — |
| ts_net.test | LINK | 0.444035 | 1.602417 | 3.146247 | — | — | — |
| ts_net_select.test | LINK | 0.460949 | 1.655247 | 3.121002 | — | — | — |
| ts_netfwd.test | LINK | 0.450695 | 1.627714 | 3.242589 | — | — | — |
| ts_netfwd_select.test | LINK | 0.473483 | 1.675845 | 3.236239 | — | — | — |
| ts_socket.test | LINK | 0.367794 | 1.282078 | 2.473683 | — | — | — |
| ts_socket_select.test | LINK | 0.374582 | 1.300878 | 2.443862 | — | — | — |
| ts_timer.test | LINK | 0.385226 | 1.140918 | 2.126452 | — | — | — |
| ts_timer_select.test | LINK | 0.344710 | 1.196047 | 2.165628 | — | — | — |
| use_awaitable.test | LINK | 0.124422 | 0.392963 | 0.562928 | — | — | — |
| use_awaitable_select.test | LINK | 0.168969 | 0.377742 | 0.575792 | — | — | — |
| wait_traits.test | LINK | 0.165230 | 0.393580 | 0.598834 | — | — | — |
| wait_traits_select.test | LINK | 0.188227 | 0.394381 | 0.567671 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.194288 | 0.398275 | 0.568983 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.198025 | 0.391031 | 0.598907 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.184314 | 0.396371 | 0.587565 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.194620 | 0.390519 | 0.572816 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.195717 | 0.396864 | 0.561052 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.192709 | 0.394985 | 0.598059 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.196083 | 0.400985 | 0.593331 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.186805 | 0.376733 | 0.574710 | — | — | — |
| windows_object_handle.test | LINK | 0.509746 | 1.046739 | 1.515130 | — | — | — |
| windows_object_handle_select.test | LINK | 0.524766 | 1.101227 | 2.045999 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.548944 | 1.121220 | 1.714067 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.557875 | 1.178110 | 2.216758 | — | — | — |
| windows_random_access_handle.test | LINK | 0.505902 | 1.021485 | 1.522206 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.523299 | 1.102195 | 2.023019 | — | — | — |
| windows_stream_handle.test | LINK | 0.506829 | 1.059200 | 1.564926 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.526364 | 1.122663 | 1.995584 | — | — | — |
| writable_pipe.test | LINK | 0.867665 | 4.217880 | 4.350807 | — | — | — |
| writable_pipe_select.test | LINK | 0.902597 | 4.397946 | 4.736017 | — | — | — |
| write.test | RUN | 3.908860 | 21.299260 | 23.571824 | 0.003048 | 0.002545 | 0.002889 |
| write_select.test | RUN | 3.931356 | 21.387792 | 23.780332 | 0.002959 | 0.002845 | 0.002857 |
| write_at.test | RUN | 3.823755 | 28.709946 | 29.196038 | 0.003325 | 0.003283 | 0.003172 |
| write_at_select.test | RUN | 3.792663 | 28.912168 | 29.570740 | 0.003528 | 0.003012 | 0.003150 |
| any_executor.test | RUN | 1.308766 | 9.991663 | 9.752576 | 0.003044 | 0.002480 | 0.002756 |
| blocking.test | RUN | 2.942208 | 12.237564 | 20.254004 | 0.008897 | 0.008355 | 0.009006 |
| blocking_adaptation.test | RUN | 1.387339 | 5.391397 | 9.292730 | 0.004150 | 0.004084 | 0.004886 |
| context_as.test | RUN | 0.775493 | 3.784276 | 3.114588 | 0.002160 | 0.002338 | 0.001826 |
| executor.test | RUN | 0.214194 | 0.412263 | 0.608485 | 0.001836 | 0.001956 | 0.002037 |
| inline_exception_handling.test | RUN | 2.599937 | 11.643327 | 18.657107 | 0.005700 | 0.005779 | 0.007472 |
| invocable_archetype.test | RUN | 0.196155 | 0.399704 | 0.584589 | 0.001508 | 0.002001 | 0.001961 |
| mapping.test | RUN | 2.674336 | 11.770925 | 19.736361 | 0.005874 | 0.006009 | 0.005822 |
| outstanding_work.test | RUN | 1.338180 | 5.165633 | 8.699662 | 0.005001 | 0.004538 | 0.004752 |
| prefer_only.test | RUN | 0.452361 | 2.152279 | 2.065779 | 0.001844 | 0.002117 | 0.001975 |
| relationship.test | RUN | 0.948801 | 4.383129 | 7.978466 | 0.003237 | 0.003317 | 0.003205 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.013×, 1.004× | 0.997× |
| clang | 0.992× | 0.995×, 0.989× | 0.985× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 4 | 0.001944s | 0.001996s | 0.001972s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001915s | 0.001941s | 0.001937s | byte equality observed |
| any_completion_handler.test | 8 | 0.001524s | 0.001517s | 0.001497s | byte equality observed |
| any_completion_handler_select.test | 5 | 0.001521s | 0.001523s | 0.001547s | byte equality observed |
| any_io_executor.test | 5 | 0.001929s | 0.001918s | 0.001945s | byte equality observed |
| any_io_executor_select.test | 3 | 0.001930s | 0.001891s | 0.001880s | byte equality observed |
| append.test | 9 | 0.001445s | 0.001460s | 0.001446s | byte equality observed |
| append_select.test | 9 | 0.001422s | 0.001400s | 0.001433s | byte equality observed |
| as_tuple.test | 8 | 0.001564s | 0.001536s | 0.001576s | byte equality observed |
| as_tuple_select.test | 8 | 0.001468s | 0.001458s | 0.001458s | byte equality observed |
| bind_allocator.test | 1 | 0.001855s | 0.001938s | 0.001937s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001608s | 0.001610s | 0.001546s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001321s | 0.001338s | 0.001296s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001226s | 0.001234s | 0.001201s | byte equality observed |
| bind_executor.test | 1 | 0.001870s | 0.001852s | 0.001858s | byte equality observed |
| bind_executor_select.test | 1 | 0.002109s | 0.002108s | 0.002050s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001293s | 0.001287s | 0.001295s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001283s | 0.001329s | 0.001315s | byte equality observed |
| buffer.test | 10 | 0.001258s | 0.001246s | 0.001254s | byte equality observed |
| buffer_select.test | 10 | 0.001246s | 0.001246s | 0.001238s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001596s | 0.001573s | 0.001641s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001578s | 0.001536s | 0.001577s | byte equality observed |
| buffered_stream.test | 10 | 0.001616s | 0.001629s | 0.001637s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001611s | 0.001603s | 0.001572s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001610s | 0.001572s | 0.001567s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001624s | 0.001546s | 0.001563s | byte equality observed |
| buffers_iterator.test | 10 | 0.001232s | 0.001204s | 0.001210s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001190s | 0.001194s | 0.001217s | byte equality observed |
| cancel_after.test | 1 | 0.003320s | 0.003590s | 0.003377s | byte equality observed |
| cancel_after_select.test | 1 | 0.002851s | 0.003002s | 0.002848s | byte equality observed |
| cancel_at.test | 1 | 0.003512s | 0.003933s | 0.003373s | byte equality observed |
| cancel_at_select.test | 1 | 0.003361s | 0.003605s | 0.003278s | byte equality observed |
| co_composed.test | 10 | 0.001250s | 0.001250s | 0.001263s | byte equality observed |
| co_composed_select.test | 8 | 0.001227s | 0.001281s | 0.001266s | byte equality observed |
| compose.test | 1 | 0.001854s | 0.001922s | 0.001890s | byte equality observed |
| compose_select.test | 1 | 0.001558s | 0.001582s | 0.001526s | byte equality observed |
| composed.test | 1 | 0.002137s | 0.002154s | 0.002076s | byte equality observed |
| composed_select.test | 1 | 0.001622s | 0.001691s | 0.001589s | byte equality observed |
| config.test | 8 | 0.001305s | 0.001341s | 0.001284s | byte equality observed |
| config_select.test | 10 | 0.001303s | 0.001347s | 0.001303s | byte equality observed |
| connect_pipe.test | 10 | 0.001348s | 0.001322s | 0.001354s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001346s | 0.001342s | 0.001334s | byte equality observed |
| consign.test | 10 | 0.001348s | 0.001371s | 0.001305s | byte equality observed |
| consign_select.test | 10 | 0.001243s | 0.001259s | 0.001234s | byte equality observed |
| deadline_timer.test | 1 | 0.002595s | 0.002627s | 0.002564s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002305s | 0.002346s | 0.002339s | byte equality observed |
| deferred.test | 10 | 0.001135s | 0.001146s | 0.001149s | byte equality observed |
| deferred_select.test | 10 | 0.001081s | 0.001107s | 0.001092s | byte equality observed |
| disposition.test | 10 | 0.001141s | 0.001160s | 0.001130s | byte equality observed |
| disposition_select.test | 10 | 0.001140s | 0.001135s | 0.001127s | byte equality observed |
| error.test | 10 | 0.001108s | 0.001122s | 0.001108s | byte equality observed |
| error_select.test | 10 | 0.001105s | 0.001123s | 0.001101s | byte equality observed |
| inline_executor.test | 10 | 0.001116s | 0.001126s | 0.001116s | byte equality observed |
| inline_executor_select.test | 10 | 0.001126s | 0.001142s | 0.001137s | byte equality observed |
| inline_or_executor.test | 10 | 0.001133s | 0.001166s | 0.001126s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001130s | 0.001144s | 0.001138s | byte equality observed |
| io_context.test | 1 | 0.002096s | 0.002103s | 0.002153s | byte equality observed |
| io_context_select.test | 1 | 0.002368s | 0.002462s | 0.002416s | byte equality observed |
| io_context_strand.test | 1 | 0.002455s | 0.002479s | 0.002418s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002145s | 0.002124s | 0.002112s | byte equality observed |
| ip_host_name.test | 10 | 0.001152s | 0.001158s | 0.001143s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001100s | 0.001117s | 0.001095s | byte equality observed |
| ip_icmp.test | 10 | 0.001147s | 0.001153s | 0.001122s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001139s | 0.001166s | 0.001132s | byte equality observed |
| ip_multicast.test | 10 | 0.001236s | 0.001244s | 0.001232s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001208s | 0.001220s | 0.001215s | byte equality observed |
| ip_tcp.test | 10 | 0.001728s | 0.001709s | 0.001728s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001649s | 0.001658s | 0.001656s | byte equality observed |
| ip_udp.test | 10 | 0.001258s | 0.001266s | 0.001250s | byte equality observed |
| ip_udp_select.test | 10 | 0.001244s | 0.001295s | 0.001237s | byte equality observed |
| ip_unicast.test | 10 | 0.001210s | 0.001401s | 0.001194s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001185s | 0.001330s | 0.001172s | byte equality observed |
| ip_v6_only.test | 10 | 0.001265s | 0.001322s | 0.001201s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001309s | 0.001384s | 0.001182s | byte equality observed |
| is_read_buffered.test | 10 | 0.001237s | 0.001242s | 0.001112s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001264s | 0.001289s | 0.001175s | byte equality observed |
| is_write_buffered.test | 10 | 0.001287s | 0.001229s | 0.001241s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001236s | 0.001224s | 0.001236s | byte equality observed |
| prepend.test | 10 | 0.001301s | 0.001343s | 0.001293s | byte equality observed |
| prepend_select.test | 10 | 0.001290s | 0.001323s | 0.001261s | byte equality observed |
| read.test | 10 | 0.001730s | 0.001695s | 0.001713s | byte equality observed |
| read_at.test | 9 | 0.002109s | 0.002244s | 0.002077s | byte equality observed |
| read_at_select.test | 9 | 0.002075s | 0.002209s | 0.002122s | byte equality observed |
| read_select.test | 10 | 0.001772s | 0.001773s | 0.001669s | byte equality observed |
| read_until.test | 10 | 0.001462s | 0.001431s | 0.001412s | byte equality observed |
| read_until_select.test | 10 | 0.001454s | 0.001440s | 0.001384s | byte equality observed |
| recycling_allocator.test | 10 | 0.001233s | 0.001215s | 0.001223s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001219s | 0.001272s | 0.001267s | byte equality observed |
| signal_set.test | 10 | 0.001238s | 0.001238s | 0.001238s | byte equality observed |
| signal_set_select.test | 10 | 0.001277s | 0.001341s | 0.001214s | byte equality observed |
| socket_base.test | 10 | 0.001344s | 0.001371s | 0.001354s | byte equality observed |
| socket_base_select.test | 10 | 0.001320s | 0.001412s | 0.001346s | byte equality observed |
| spawn.test | 10 | 0.001462s | 0.001513s | 0.001446s | byte equality observed |
| spawn_select.test | 10 | 0.001437s | 0.001472s | 0.001420s | byte equality observed |
| static_thread_pool.test | 10 | 0.001222s | 0.001248s | 0.001228s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001199s | 0.001151s | 0.001146s | byte equality observed |
| strand.test | 1 | 0.002224s | 0.002220s | 0.002207s | byte equality observed |
| strand_select.test | 1 | 0.001836s | 0.001808s | 0.001861s | byte equality observed |
| streambuf.test | 10 | 0.001243s | 0.001234s | 0.001221s | byte equality observed |
| streambuf_select.test | 10 | 0.001242s | 0.001244s | 0.001234s | byte equality observed |
| thread_pool.test | 8 | 0.002832s | 0.002852s | 0.002863s | byte equality observed |
| thread_pool_select.test | 9 | 0.002844s | 0.002798s | 0.002827s | byte equality observed |
| write.test | 10 | 0.001823s | 0.001780s | 0.001778s | byte equality observed |
| write_at.test | 10 | 0.001995s | 0.001975s | 0.001856s | byte equality observed |
| write_at_select.test | 10 | 0.001922s | 0.001960s | 0.001871s | byte equality observed |
| write_select.test | 10 | 0.001862s | 0.001843s | 0.001733s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
