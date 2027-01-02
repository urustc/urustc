# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.536791 | 3.170261 | 2.670152 | 0.002289 | 0.002372 | 0.002473 |
| any_completion_executor_select.test | RUN | 0.562107 | 3.179295 | 2.785575 | 0.001916 | 0.002351 | 0.002422 |
| any_completion_handler.test | RUN | 0.603589 | 2.894554 | 2.440659 | 0.001807 | 0.001657 | 0.001900 |
| any_completion_handler_select.test | RUN | 0.629535 | 3.022104 | 2.592914 | 0.001801 | 0.002006 | 0.001834 |
| any_io_executor.test | RUN | 0.581181 | 3.414653 | 2.999093 | 0.002086 | 0.002202 | 0.002324 |
| any_io_executor_select.test | RUN | 0.597483 | 3.399799 | 3.035559 | 0.002298 | 0.002330 | 0.002112 |
| append.test | RUN | 0.512108 | 2.740949 | 2.224822 | 0.001686 | 0.002250 | 0.001734 |
| append_select.test | RUN | 0.519820 | 2.890328 | 2.163551 | 0.001634 | 0.001849 | 0.001902 |
| as_tuple.test | RUN | 0.680971 | 3.327524 | 3.109655 | 0.001573 | 0.001996 | 0.001656 |
| as_tuple_select.test | RUN | 0.692467 | 3.272076 | 3.165790 | 0.001785 | 0.001798 | 0.001862 |
| associated_allocator.test | LINK | 0.146446 | 0.283842 | 0.326417 | — | — | — |
| associated_allocator_select.test | LINK | 0.152985 | 0.270340 | 0.332363 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.147472 | 0.293210 | 0.356699 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.148554 | 0.289764 | 0.373701 | — | — | — |
| associated_executor.test | LINK | 0.221393 | 0.509234 | 0.573885 | — | — | — |
| associated_executor_select.test | LINK | 0.226540 | 0.521611 | 0.622068 | — | — | — |
| associated_immediate_executor.test | LINK | 0.209661 | 0.472569 | 0.610179 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.204440 | 0.487240 | 0.516748 | — | — | — |
| associator.test | LINK | 0.111898 | 0.223085 | 0.276440 | — | — | — |
| associator_select.test | LINK | 0.118354 | 0.219450 | 0.293534 | — | — | — |
| awaitable.test | LINK | 0.113830 | 0.235529 | 0.284065 | — | — | — |
| awaitable_select.test | LINK | 0.113842 | 0.224533 | 0.260465 | — | — | — |
| basic_datagram_socket.test | LINK | 0.348418 | 0.731741 | 1.038881 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.336869 | 0.744305 | 1.041970 | — | — | — |
| basic_deadline_timer.test | LINK | 0.393651 | 0.840745 | 1.148498 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.406793 | 0.862659 | 1.213799 | — | — | — |
| basic_file.test | LINK | 0.116449 | 0.226569 | 0.277413 | — | — | — |
| basic_file_select.test | LINK | 0.118084 | 0.233538 | 0.278650 | — | — | — |
| basic_random_access_file.test | LINK | 0.113984 | 0.228886 | 0.272120 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.112744 | 0.229462 | 0.275738 | — | — | — |
| basic_raw_socket.test | LINK | 0.335230 | 0.705057 | 1.017574 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.354254 | 0.738492 | 1.059104 | — | — | — |
| basic_readable_pipe.test | LINK | 0.340648 | 0.678927 | 0.882515 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.353968 | 0.728435 | 1.074201 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.330733 | 0.706923 | 1.027040 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.347938 | 0.725312 | 1.058386 | — | — | — |
| basic_signal_set.test | LINK | 0.314594 | 0.653203 | 0.826016 | — | — | — |
| basic_signal_set_select.test | LINK | 0.326580 | 0.701537 | 0.997566 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.337728 | 0.714932 | 1.020739 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.343824 | 0.749154 | 1.037194 | — | — | — |
| basic_stream_file.test | LINK | 0.114141 | 0.224810 | 0.286576 | — | — | — |
| basic_stream_file_select.test | LINK | 0.114855 | 0.228374 | 0.277393 | — | — | — |
| basic_stream_socket.test | LINK | 0.340301 | 0.701166 | 1.026927 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.344534 | 0.730817 | 1.050273 | — | — | — |
| basic_streambuf.test | LINK | 0.166730 | 0.312451 | 0.404447 | — | — | — |
| basic_streambuf_select.test | LINK | 0.171376 | 0.310272 | 0.404686 | — | — | — |
| basic_waitable_timer.test | LINK | 0.328467 | 0.672969 | 0.964626 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.341378 | 0.703973 | 1.008330 | — | — | — |
| basic_writable_pipe.test | LINK | 0.338845 | 0.694308 | 0.924444 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.351678 | 0.778133 | 1.088227 | — | — | — |
| bind_allocator.test | RUN | 0.598320 | 2.658439 | 2.472468 | 0.002070 | 0.002078 | 0.001902 |
| bind_allocator_select.test | RUN | 0.627838 | 2.731707 | 2.430528 | 0.001837 | 0.002940 | 0.002200 |
| bind_cancellation_slot.test | RUN | 0.622484 | 2.695850 | 2.497272 | 0.001429 | 0.001510 | 0.001420 |
| bind_cancellation_slot_select.test | RUN | 0.628045 | 2.701941 | 2.404767 | 0.001187 | 0.001315 | 0.001361 |
| bind_executor.test | RUN | 0.418584 | 1.858887 | 1.565432 | 0.001918 | 0.002067 | 0.002248 |
| bind_executor_select.test | RUN | 0.430557 | 1.895687 | 1.553485 | 0.001760 | 0.001978 | 0.001929 |
| bind_immediate_executor.test | RUN | 0.291531 | 1.551729 | 0.973346 | 0.001300 | 0.001390 | 0.001416 |
| bind_immediate_executor_select.test | RUN | 0.302066 | 1.528906 | 1.108078 | 0.001309 | 0.001334 | 0.001397 |
| buffer.test | RUN | 0.185146 | 0.626777 | 0.576079 | 0.001356 | 0.001298 | 0.001324 |
| buffer_select.test | RUN | 0.185362 | 0.627652 | 0.575217 | 0.001356 | 0.001302 | 0.001297 |
| buffer_registration.test | LINK | 0.145897 | 0.326237 | 0.346467 | — | — | — |
| buffer_registration_select.test | LINK | 0.145789 | 0.334841 | 0.350241 | — | — | — |
| buffered_read_stream.test | RUN | 0.630752 | 4.097440 | 3.575330 | 0.001772 | 0.002418 | 0.002258 |
| buffered_read_stream_select.test | RUN | 0.639308 | 4.214008 | 3.606675 | 0.001705 | 0.002354 | 0.002268 |
| buffered_stream.test | RUN | 0.808288 | 6.620391 | 6.397796 | 0.002014 | 0.002410 | 0.002414 |
| buffered_stream_select.test | RUN | 0.829193 | 6.801877 | 6.275351 | 0.002222 | 0.002342 | 0.002100 |
| buffered_write_stream.test | RUN | 1.015702 | 5.914949 | 5.524541 | 0.002162 | 0.002240 | 0.002044 |
| buffered_write_stream_select.test | RUN | 1.012730 | 5.961003 | 5.276384 | 0.001842 | 0.002316 | 0.002186 |
| buffers_iterator.test | RUN | 0.232887 | 0.515271 | 0.824741 | 0.001630 | 0.001742 | 0.001584 |
| buffers_iterator_select.test | RUN | 0.240244 | 0.514235 | 0.825223 | 0.001724 | 0.001786 | 0.001674 |
| cancel_after.test | RUN | 0.841010 | 4.495939 | 3.866567 | 0.003944 | 0.004266 | 0.004284 |
| cancel_after_select.test | RUN | 0.863860 | 4.522607 | 3.850056 | 0.003857 | 0.003972 | 0.004116 |
| cancel_at.test | RUN | 0.683923 | 4.167769 | 3.846566 | 0.003353 | 0.003418 | 0.004019 |
| cancel_at_select.test | RUN | 0.702424 | 3.973265 | 3.775085 | 0.003105 | 0.003334 | 0.003723 |
| cancellation_signal.test | LINK | 0.100937 | 0.201700 | 0.237167 | — | — | — |
| cancellation_signal_select.test | LINK | 0.101148 | 0.194192 | 0.328608 | — | — | — |
| cancellation_state.test | LINK | 0.101673 | 0.197407 | 0.352481 | — | — | — |
| cancellation_state_select.test | LINK | 0.112872 | 0.197513 | 0.348146 | — | — | — |
| cancellation_type.test | LINK | 0.107677 | 0.157217 | 0.284895 | — | — | — |
| cancellation_type_select.test | LINK | 0.111795 | 0.158564 | 0.285635 | — | — | — |
| co_composed.test | RUN | 0.112643 | 0.161592 | 0.284240 | 0.001614 | 0.001774 | 0.001502 |
| co_composed_select.test | RUN | 0.114980 | 0.203194 | 0.267628 | 0.001536 | 0.001688 | 0.001420 |
| co_spawn.test | LINK | 0.110687 | 0.221995 | 0.279785 | — | — | — |
| co_spawn_select.test | LINK | 0.112550 | 0.221067 | 0.289494 | — | — | — |
| completion_condition.test | LINK | 0.147887 | 0.341774 | 0.387707 | — | — | — |
| completion_condition_select.test | LINK | 0.144335 | 0.338966 | 0.385936 | — | — | — |
| compose.test | RUN | 0.729517 | 3.427005 | 3.274282 | 0.002419 | 0.002100 | 0.002418 |
| compose_select.test | RUN | 0.733087 | 3.394808 | 3.215839 | 0.002206 | 0.002200 | 0.002250 |
| composed.test | RUN | 0.710972 | 3.404188 | 3.169540 | 0.001806 | 0.001980 | 0.001808 |
| composed_select.test | RUN | 0.642271 | 3.318660 | 3.149207 | 0.001808 | 0.001893 | 0.001904 |
| config.test | RUN | 0.339028 | 2.099006 | 1.312409 | 0.001660 | 0.001912 | 0.001754 |
| config_select.test | RUN | 0.378598 | 2.196915 | 1.563926 | 0.001888 | 0.001774 | 0.001803 |
| connect.test | LINK | 1.164900 | 7.240554 | 6.720788 | — | — | — |
| connect_select.test | LINK | 1.160219 | 7.244849 | 6.634841 | — | — | — |
| connect_pipe.test | RUN | 0.582952 | 2.743827 | 2.437850 | 0.001955 | 0.001938 | 0.001886 |
| connect_pipe_select.test | RUN | 0.609715 | 2.877038 | 2.598381 | 0.001574 | 0.001902 | 0.001831 |
| consign.test | RUN | 0.487691 | 2.739091 | 2.222876 | 0.001704 | 0.001828 | 0.001911 |
| consign_select.test | RUN | 0.493912 | 2.792359 | 2.171897 | 0.001776 | 0.001873 | 0.001499 |
| coroutine.test | LINK | 0.122404 | 0.273809 | 0.314790 | — | — | — |
| coroutine_select.test | LINK | 0.120405 | 0.275591 | 0.311646 | — | — | — |
| deadline_timer.test | RUN | 0.719504 | 3.509119 | 3.203179 | 0.003201 | 0.003202 | 0.002958 |
| deadline_timer_select.test | RUN | 0.721439 | 3.440474 | 3.166576 | 0.002821 | 0.003671 | 0.003463 |
| deferred.test | RUN | 0.125999 | 0.246556 | 0.290121 | 0.001559 | 0.001794 | 0.001708 |
| deferred_select.test | RUN | 0.128614 | 0.249961 | 0.304474 | 0.001692 | 0.001699 | 0.001570 |
| detached.test | LINK | 0.150016 | 0.277907 | 0.322414 | — | — | — |
| detached_select.test | LINK | 0.141942 | 0.277240 | 0.330470 | — | — | — |
| disposition.test | RUN | 0.143531 | 0.659313 | 0.591423 | 0.001263 | 0.001875 | 0.001800 |
| disposition_select.test | RUN | 0.135002 | 0.664687 | 0.605676 | 0.001391 | 0.001806 | 0.001816 |
| error.test | RUN | 0.129576 | 0.600486 | 0.543834 | 0.001284 | 0.001714 | 0.001812 |
| error_select.test | RUN | 0.124614 | 0.604824 | 0.554027 | 0.001267 | 0.001746 | 0.001770 |
| file_base.test | LINK | 0.157611 | 0.535313 | 0.616984 | — | — | — |
| file_base_select.test | LINK | 0.157022 | 0.557779 | 0.489306 | — | — | — |
| fwd_first.test | LINK | 0.352928 | 0.881062 | 1.109341 | — | — | — |
| fwd_last.test | LINK | 0.346298 | 0.741653 | 1.102301 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.141261 | 0.313655 | 0.395586 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.136119 | 0.319839 | 0.399085 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.542828 | 2.775674 | 2.253156 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.524189 | 2.825440 | 2.210135 | — | — | — |
| generic_raw_protocol.test | LINK | 0.559384 | 2.891152 | 2.244259 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.541585 | 2.960490 | 2.273065 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.460891 | 2.403137 | 2.011440 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.458736 | 2.450991 | 2.000402 | — | — | — |
| generic_stream_protocol.test | LINK | 0.492663 | 2.633764 | 2.207491 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.485065 | 2.651564 | 2.194778 | — | — | — |
| high_resolution_timer.test | LINK | 0.216053 | 0.501038 | 0.619989 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.219968 | 0.490333 | 0.653817 | — | — | — |
| immediate.test | LINK | 0.151248 | 0.353617 | 0.388043 | — | — | — |
| immediate_select.test | LINK | 0.150991 | 0.355075 | 0.394727 | — | — | — |
| inline_executor.test | RUN | 0.182029 | 0.539768 | 0.577364 | 0.001354 | 0.001372 | 0.001440 |
| inline_executor_select.test | RUN | 0.186080 | 0.550156 | 0.606622 | 0.001236 | 0.001381 | 0.001425 |
| inline_or_executor.test | RUN | 0.307811 | 1.610480 | 1.167138 | 0.001252 | 0.001385 | 0.001410 |
| inline_or_executor_select.test | RUN | 0.307810 | 1.638928 | 1.312767 | 0.001285 | 0.001362 | 0.001462 |
| io_context.test | RUN | 0.432403 | 2.442502 | 2.044927 | 0.002121 | 0.003708 | 0.002336 |
| io_context_select.test | RUN | 0.430262 | 2.400145 | 2.074043 | 0.002180 | 0.002308 | 0.002258 |
| io_context_strand.test | RUN | 0.421455 | 2.073821 | 1.789099 | 0.002202 | 0.002216 | 0.002199 |
| io_context_strand_select.test | RUN | 0.429477 | 2.064485 | 1.804855 | 0.001784 | 0.002198 | 0.002296 |
| ip_address.test | LINK | 0.153886 | 0.510826 | 0.747558 | — | — | — |
| ip_address_select.test | LINK | 0.155293 | 0.499387 | 0.506713 | — | — | — |
| ip_address_v4.test | LINK | 0.159284 | 0.523843 | 0.843469 | — | — | — |
| ip_address_v4_select.test | LINK | 0.162183 | 0.527409 | 0.879092 | — | — | — |
| ip_address_v6.test | LINK | 0.194033 | 0.714484 | 1.045676 | — | — | — |
| ip_address_v6_select.test | LINK | 0.194067 | 0.722438 | 1.017871 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.142082 | 0.498396 | 0.676482 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.141305 | 0.432546 | 0.664993 | — | — | — |
| ip_basic_resolver.test | LINK | 0.217177 | 0.752091 | 0.999001 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.218001 | 0.768730 | 1.024132 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.081689 | 0.233927 | 0.274753 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.081636 | 0.233951 | 0.283553 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.141515 | 0.489297 | 0.677451 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.139044 | 0.491020 | 0.667096 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.136085 | 0.478567 | 0.602401 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.136204 | 0.472306 | 0.603448 | — | — | — |
| ip_host_name.test | RUN | 0.143927 | 0.616903 | 0.685430 | 0.001286 | 0.001705 | 0.001781 |
| ip_host_name_select.test | RUN | 0.144110 | 0.616758 | 0.684872 | 0.001278 | 0.001506 | 0.001750 |
| ip_icmp.test | RUN | 0.654478 | 6.034836 | 4.879064 | 0.001338 | 0.001814 | 0.001832 |
| ip_icmp_select.test | RUN | 0.646061 | 6.168333 | 4.794289 | 0.001410 | 0.002016 | 0.001371 |
| ip_multicast.test | RUN | 0.373619 | 2.922051 | 2.678400 | 0.001376 | 0.001630 | 0.002142 |
| ip_multicast_select.test | RUN | 0.384431 | 2.884510 | 2.626936 | 0.001342 | 0.001890 | 0.001862 |
| ip_resolver_query_base.test | LINK | 0.093896 | 0.254829 | 0.298004 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.091083 | 0.256781 | 0.311762 | — | — | — |
| ip_tcp.test | RUN | 0.949911 | 8.745180 | 7.698181 | 0.001955 | 0.002486 | 0.002532 |
| ip_tcp_select.test | RUN | 0.955067 | 9.124595 | 7.512990 | 0.001790 | 0.002522 | 0.002609 |
| ip_udp.test | RUN | 0.674890 | 6.275711 | 5.176536 | 0.001349 | 0.002030 | 0.002144 |
| ip_udp_select.test | RUN | 0.665759 | 6.419587 | 5.013410 | 0.001460 | 0.002062 | 0.002150 |
| ip_unicast.test | RUN | 0.346950 | 2.634334 | 2.414927 | 0.001067 | 0.001935 | 0.001906 |
| ip_unicast_select.test | RUN | 0.343782 | 2.623558 | 2.363717 | 0.001300 | 0.001937 | 0.001589 |
| ip_v6_only.test | RUN | 0.362310 | 2.741563 | 2.465731 | 0.001244 | 0.001954 | 0.001530 |
| ip_v6_only_select.test | RUN | 0.360240 | 2.831817 | 2.405466 | 0.001227 | 0.001611 | 0.001557 |
| is_read_buffered.test | RUN | 0.262181 | 0.833680 | 1.254079 | 0.001302 | 0.001630 | 0.001464 |
| is_read_buffered_select.test | RUN | 0.265603 | 0.838672 | 1.300207 | 0.001074 | 0.001742 | 0.001326 |
| is_write_buffered.test | RUN | 0.251072 | 0.827949 | 1.214972 | 0.001252 | 0.001476 | 0.001748 |
| is_write_buffered_select.test | RUN | 0.257047 | 0.871516 | 1.245157 | 0.001184 | 0.001672 | 0.001484 |
| local_basic_endpoint.test | LINK | 0.141054 | 0.474530 | 0.632066 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.143135 | 0.455255 | 0.635671 | — | — | — |
| local_connect_pair.test | LINK | 0.353670 | 2.656082 | 2.259090 | — | — | — |
| local_connect_pair_select.test | LINK | 0.352295 | 2.626583 | 2.215317 | — | — | — |
| local_datagram_protocol.test | LINK | 0.453785 | 3.581838 | 3.188625 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.468890 | 3.601295 | 3.098732 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.471464 | 3.567726 | 3.136180 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.468605 | 3.620446 | 3.119308 | — | — | — |
| local_stream_protocol.test | LINK | 0.443655 | 3.409041 | 2.983417 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.442746 | 3.385078 | 2.940434 | — | — | — |
| placeholders.test | LINK | 0.082657 | 0.263033 | 0.312269 | — | — | — |
| placeholders_select.test | LINK | 0.083403 | 0.264490 | 0.311697 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.225877 | 0.746874 | 0.930488 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.230076 | 0.795286 | 1.098752 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.230960 | 0.709326 | 0.922661 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.238643 | 0.737525 | 1.104976 | — | — | — |
| posix_descriptor_base.test | LINK | 0.099642 | 0.283139 | 0.298217 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.103892 | 0.299602 | 0.292345 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.434282 | 3.306842 | 2.929871 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.459002 | 3.336395 | 2.975773 | — | — | — |
| prepend.test | RUN | 0.502579 | 2.632604 | 2.204900 | 0.001900 | 0.001385 | 0.001854 |
| prepend_select.test | RUN | 0.517748 | 2.690928 | 2.205764 | 0.001688 | 0.001809 | 0.001856 |
| random_access_file.test | LINK | 0.312680 | 0.617451 | 0.738349 | — | — | — |
| random_access_file_select.test | LINK | 0.320743 | 0.661369 | 0.902161 | — | — | — |
| read.test | RUN | 2.237564 | 17.428181 | 13.497563 | 0.002288 | 0.001981 | 0.002428 |
| read_select.test | RUN | 2.262506 | 17.328393 | 13.674448 | 0.002168 | 0.001903 | 0.002466 |
| read_at.test | RUN | 2.192728 | 25.100976 | 18.989908 | 0.002346 | 0.002593 | 0.003120 |
| read_at_select.test | RUN | 2.223308 | 25.053094 | 19.147807 | 0.002686 | 0.002701 | 0.002056 |
| read_until.test | RUN | 1.007030 | 6.357871 | 5.279786 | 0.001734 | 0.001978 | 0.001901 |
| read_until_select.test | RUN | 1.019295 | 6.403214 | 5.483661 | 0.001703 | 0.001862 | 0.001872 |
| readable_pipe.test | LINK | 0.525216 | 2.657037 | 2.352006 | — | — | — |
| readable_pipe_select.test | LINK | 0.550421 | 2.761791 | 2.408488 | — | — | — |
| recycling_allocator.test | RUN | 0.173063 | 0.411271 | 0.444142 | 0.001578 | 0.001622 | 0.001564 |
| recycling_allocator_select.test | RUN | 0.172223 | 0.404222 | 0.444637 | 0.001549 | 0.001707 | 0.001454 |
| redirect_disposition.test | LINK | 0.676071 | 3.776916 | 3.538320 | — | — | — |
| redirect_disposition_select.test | LINK | 0.686812 | 3.741144 | 3.419738 | — | — | — |
| redirect_error.test | LINK | 0.629230 | 3.199929 | 3.028433 | — | — | — |
| redirect_error_select.test | LINK | 0.628022 | 3.161741 | 2.983389 | — | — | — |
| registered_buffer.test | LINK | 0.160498 | 0.314186 | 0.403697 | — | — | — |
| registered_buffer_select.test | LINK | 0.161476 | 0.305373 | 0.405691 | — | — | — |
| signal_set.test | RUN | 0.495325 | 2.597910 | 2.164815 | 0.001595 | 0.001981 | 0.001816 |
| signal_set_select.test | RUN | 0.502699 | 2.723624 | 2.377531 | 0.001482 | 0.001796 | 0.001744 |
| signal_set_base.test | LINK | 0.134447 | 0.243089 | 0.309134 | — | — | — |
| signal_set_base_select.test | LINK | 0.135299 | 0.252898 | 0.303799 | — | — | — |
| socket_base.test | RUN | 0.623099 | 4.172534 | 3.324428 | 0.001891 | 0.001801 | 0.001982 |
| socket_base_select.test | RUN | 0.618009 | 4.019590 | 3.286856 | 0.001636 | 0.002170 | 0.001735 |
| spawn.test | RUN | 1.028744 | 6.402019 | 5.761997 | 0.001737 | 0.002148 | 0.002163 |
| spawn_select.test | RUN | 1.053223 | 6.387413 | 5.752716 | 0.001642 | 0.002080 | 0.002208 |
| static_thread_pool.test | RUN | 0.291133 | 0.622650 | 0.677007 | 0.001648 | 0.001684 | 0.001768 |
| static_thread_pool_select.test | RUN | 0.300337 | 0.672386 | 0.896216 | 0.001410 | 0.001801 | 0.001781 |
| steady_timer.test | LINK | 0.310528 | 0.713652 | 1.084847 | — | — | — |
| steady_timer_select.test | LINK | 0.315776 | 0.739922 | 1.037790 | — | — | — |
| strand.test | RUN | 0.676987 | 3.585079 | 3.489167 | 0.002244 | 0.002372 | 0.002648 |
| strand_select.test | RUN | 0.697948 | 3.579996 | 3.388531 | 0.002123 | 0.002385 | 0.002389 |
| stream_file.test | LINK | 0.303116 | 0.643970 | 0.802692 | — | — | — |
| stream_file_select.test | LINK | 0.318096 | 0.671090 | 0.967262 | — | — | — |
| streambuf.test | RUN | 0.133953 | 0.426678 | 0.510646 | 0.001219 | 0.001353 | 0.001790 |
| streambuf_select.test | RUN | 0.133870 | 0.353825 | 0.527115 | 0.001283 | 0.001446 | 0.001393 |
| system_timer.test | LINK | 0.451530 | 2.295866 | 2.111763 | — | — | — |
| system_timer_select.test | LINK | 0.445342 | 2.293031 | 1.987126 | — | — | — |
| system_context.test | LINK | 0.196119 | 0.406577 | 0.464845 | — | — | — |
| system_context_select.test | LINK | 0.203498 | 0.446591 | 0.574728 | — | — | — |
| system_executor.test | LINK | 0.267870 | 1.344400 | 0.937779 | — | — | — |
| system_executor_select.test | LINK | 0.268551 | 1.341587 | 1.039359 | — | — | — |
| this_coro.test | LINK | 0.079283 | 0.149099 | 0.188063 | — | — | — |
| this_coro_select.test | LINK | 0.080555 | 0.152139 | 0.195749 | — | — | — |
| thread_pool.test | RUN | 0.304731 | 1.763387 | 1.211816 | 0.002202 | 0.002414 | 0.002512 |
| thread_pool_select.test | RUN | 0.309358 | 1.754980 | 1.338438 | 0.002196 | 0.002556 | 0.002493 |
| time_traits.test | LINK | 0.195299 | 0.338312 | 0.379425 | — | — | — |
| time_traits_select.test | LINK | 0.214724 | 0.333660 | 0.386077 | — | — | — |
| ts_buffer.test | LINK | 0.171563 | 0.387631 | 0.393842 | — | — | — |
| ts_buffer_select.test | LINK | 0.167137 | 0.392492 | 0.398627 | — | — | — |
| ts_executor.test | LINK | 0.240448 | 0.748339 | 0.633261 | — | — | — |
| ts_executor_select.test | LINK | 0.247078 | 0.816409 | 0.765766 | — | — | — |
| ts_internet.test | LINK | 0.260954 | 0.821978 | 0.959083 | — | — | — |
| ts_internet_select.test | LINK | 0.257434 | 0.861076 | 1.217212 | — | — | — |
| ts_io_context.test | LINK | 0.204389 | 0.639779 | 0.689795 | — | — | — |
| ts_io_context_select.test | LINK | 0.216147 | 0.679383 | 0.901534 | — | — | — |
| ts_net.test | LINK | 0.297281 | 0.989398 | 1.429621 | — | — | — |
| ts_net_select.test | LINK | 0.308127 | 1.034921 | 1.517217 | — | — | — |
| ts_netfwd.test | LINK | 0.310424 | 0.988514 | 1.468956 | — | — | — |
| ts_netfwd_select.test | LINK | 0.323647 | 1.015037 | 1.504451 | — | — | — |
| ts_socket.test | LINK | 0.253187 | 0.796561 | 1.121983 | — | — | — |
| ts_socket_select.test | LINK | 0.263881 | 0.843065 | 1.100499 | — | — | — |
| ts_timer.test | LINK | 0.227474 | 0.717607 | 0.973962 | — | — | — |
| ts_timer_select.test | LINK | 0.239898 | 0.716900 | 0.998705 | — | — | — |
| use_awaitable.test | LINK | 0.083955 | 0.225889 | 0.262046 | — | — | — |
| use_awaitable_select.test | LINK | 0.084084 | 0.230530 | 0.276185 | — | — | — |
| wait_traits.test | LINK | 0.081000 | 0.239157 | 0.264964 | — | — | — |
| wait_traits_select.test | LINK | 0.083562 | 0.235967 | 0.275771 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.082797 | 0.230199 | 0.284323 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.080039 | 0.231383 | 0.294431 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.080165 | 0.233047 | 0.265554 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.080740 | 0.235323 | 0.280003 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.080773 | 0.238926 | 0.275421 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.083549 | 0.234609 | 0.276649 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.078949 | 0.238390 | 0.264628 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.080472 | 0.243476 | 0.279566 | — | — | — |
| windows_object_handle.test | LINK | 0.216512 | 0.628256 | 0.728104 | — | — | — |
| windows_object_handle_select.test | LINK | 0.224570 | 0.660157 | 0.917276 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.211843 | 0.663744 | 0.823206 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.223623 | 0.725010 | 1.020399 | — | — | — |
| windows_random_access_handle.test | LINK | 0.205398 | 0.653947 | 0.747667 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.211542 | 0.695422 | 0.896118 | — | — | — |
| windows_stream_handle.test | LINK | 0.208082 | 0.653801 | 0.724387 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.268190 | 0.710291 | 0.900429 | — | — | — |
| writable_pipe.test | LINK | 0.535428 | 2.724697 | 2.376669 | — | — | — |
| writable_pipe_select.test | LINK | 0.555580 | 2.823290 | 2.492271 | — | — | — |
| write.test | RUN | 2.218078 | 14.419839 | 13.394349 | 0.002448 | 0.002500 | 0.002426 |
| write_select.test | RUN | 2.226528 | 14.638041 | 13.538663 | 0.002480 | 0.002452 | 0.002344 |
| write_at.test | RUN | 2.187263 | 22.549872 | 17.897394 | 0.002521 | 0.002236 | 0.002622 |
| write_at_select.test | RUN | 2.218841 | 22.762545 | 17.913090 | 0.002296 | 0.002479 | 0.002473 |
| any_executor.test | RUN | 0.768665 | 7.342433 | 5.559120 | 0.002247 | 0.002412 | 0.002570 |
| blocking.test | RUN | 1.426998 | 8.261122 | 10.261230 | 0.006315 | 0.006420 | 0.006032 |
| blocking_adaptation.test | RUN | 0.730414 | 3.432872 | 4.863486 | 0.003381 | 0.004010 | 0.003224 |
| context_as.test | RUN | 0.441328 | 2.410699 | 1.731903 | 0.001689 | 0.001954 | 0.001885 |
| executor.test | RUN | 0.118891 | 0.236692 | 0.314605 | 0.001804 | 0.001570 | 0.001606 |
| inline_exception_handling.test | RUN | 1.435472 | 7.010997 | 10.078717 | 0.006125 | 0.004634 | 0.004785 |
| invocable_archetype.test | RUN | 0.118583 | 0.233859 | 0.304810 | 0.001610 | 0.001832 | 0.001802 |
| mapping.test | RUN | 1.419502 | 7.454750 | 9.666817 | 0.004637 | 0.004936 | 0.004844 |
| outstanding_work.test | RUN | 0.684818 | 3.156228 | 4.506720 | 0.003716 | 0.003581 | 0.003781 |
| prefer_only.test | RUN | 0.246282 | 1.337013 | 1.024876 | 0.004252 | 0.001810 | 0.001796 |
| relationship.test | RUN | 0.498945 | 2.932102 | 4.653987 | 0.003697 | 0.002886 | 0.003521 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 1.001×, 0.977× | 0.979× |
| clang | 0.966× | 0.969×, 0.962× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 2 | 0.001549s | 0.001519s | 0.001670s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001469s | 0.001444s | 0.001580s | byte equality observed |
| any_completion_handler.test | 10 | 0.001192s | 0.001153s | 0.001184s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001219s | 0.001164s | 0.001183s | byte equality observed |
| any_io_executor.test | 4 | 0.001477s | 0.001455s | 0.001509s | byte equality observed |
| any_io_executor_select.test | 6 | 0.001516s | 0.001449s | 0.001498s | byte equality observed |
| append.test | 10 | 0.001116s | 0.001117s | 0.001131s | byte equality observed |
| append_select.test | 10 | 0.001114s | 0.001086s | 0.001117s | byte equality observed |
| as_tuple.test | 10 | 0.001217s | 0.001170s | 0.001196s | byte equality observed |
| as_tuple_select.test | 10 | 0.001126s | 0.001123s | 0.001179s | byte equality observed |
| bind_allocator.test | 1 | 0.001622s | 0.001559s | 0.001632s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001449s | 0.001393s | 0.001472s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001226s | 0.001132s | 0.001266s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001027s | 0.000968s | 0.001019s | byte equality observed |
| bind_executor.test | 1 | 0.001739s | 0.001642s | 0.001782s | byte equality observed |
| bind_executor_select.test | 1 | 0.002059s | 0.001907s | 0.002141s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000989s | 0.000935s | 0.000999s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000988s | 0.000922s | 0.000966s | byte equality observed |
| buffer.test | 10 | 0.000945s | 0.000880s | 0.000942s | byte equality observed |
| buffer_select.test | 10 | 0.000945s | 0.000887s | 0.000943s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001235s | 0.001190s | 0.001298s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001216s | 0.001158s | 0.001251s | byte equality observed |
| buffered_stream.test | 10 | 0.001244s | 0.001176s | 0.001257s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001215s | 0.001173s | 0.001214s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001247s | 0.001179s | 0.001255s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001239s | 0.001138s | 0.001244s | byte equality observed |
| buffers_iterator.test | 10 | 0.000945s | 0.000897s | 0.000956s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000905s | 0.000856s | 0.000907s | byte equality observed |
| cancel_after.test | 1 | 0.003564s | 0.003287s | 0.003707s | byte equality observed |
| cancel_after_select.test | 1 | 0.003274s | 0.002694s | 0.003465s | byte equality observed |
| cancel_at.test | 1 | 0.004103s | 0.003707s | 0.004000s | byte equality observed |
| cancel_at_select.test | 1 | 0.003841s | 0.003563s | 0.004062s | byte equality observed |
| co_composed.test | 10 | 0.000917s | 0.000910s | 0.000937s | byte equality observed |
| co_composed_select.test | 10 | 0.000861s | 0.000857s | 0.000889s | byte equality observed |
| compose.test | 1 | 0.001703s | 0.001571s | 0.001710s | byte equality observed |
| compose_select.test | 1 | 0.001488s | 0.001257s | 0.001450s | byte equality observed |
| composed.test | 1 | 0.002141s | 0.002030s | 0.002080s | byte equality observed |
| composed_select.test | 1 | 0.001811s | 0.001417s | 0.001835s | byte equality observed |
| config.test | 10 | 0.000975s | 0.000988s | 0.001029s | byte equality observed |
| config_select.test | 10 | 0.000962s | 0.000971s | 0.001007s | byte equality observed |
| connect_pipe.test | 10 | 0.000972s | 0.000970s | 0.001059s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000972s | 0.000951s | 0.001037s | byte equality observed |
| consign.test | 10 | 0.000992s | 0.000942s | 0.001017s | byte equality observed |
| consign_select.test | 10 | 0.000928s | 0.000923s | 0.000954s | byte equality observed |
| deadline_timer.test | 1 | 0.002350s | 0.002350s | 0.002476s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002176s | 0.002157s | 0.002304s | byte equality observed |
| deferred.test | 10 | 0.000924s | 0.000878s | 0.000940s | byte equality observed |
| deferred_select.test | 10 | 0.000871s | 0.000836s | 0.000888s | byte equality observed |
| disposition.test | 10 | 0.000922s | 0.000888s | 0.000923s | byte equality observed |
| disposition_select.test | 10 | 0.000912s | 0.000891s | 0.000935s | byte equality observed |
| error.test | 10 | 0.000880s | 0.000867s | 0.000906s | byte equality observed |
| error_select.test | 10 | 0.000881s | 0.000873s | 0.000908s | byte equality observed |
| inline_executor.test | 10 | 0.000924s | 0.000866s | 0.000920s | byte equality observed |
| inline_executor_select.test | 10 | 0.000920s | 0.000866s | 0.000927s | byte equality observed |
| inline_or_executor.test | 10 | 0.000934s | 0.000867s | 0.000928s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000924s | 0.000851s | 0.000919s | byte equality observed |
| io_context.test | 1 | 0.001871s | 0.001760s | 0.001990s | byte equality observed |
| io_context_select.test | 1 | 0.002246s | 0.002144s | 0.002287s | byte equality observed |
| io_context_strand.test | 1 | 0.002273s | 0.002188s | 0.002293s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002007s | 0.002019s | 0.002084s | byte equality observed |
| ip_host_name.test | 10 | 0.000939s | 0.000894s | 0.000936s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000895s | 0.000835s | 0.000887s | byte equality observed |
| ip_icmp.test | 10 | 0.000898s | 0.000875s | 0.000914s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000883s | 0.000854s | 0.000921s | byte equality observed |
| ip_multicast.test | 10 | 0.000959s | 0.000930s | 0.000992s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000926s | 0.000904s | 0.000983s | byte equality observed |
| ip_tcp.test | 10 | 0.001340s | 0.001265s | 0.001415s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001347s | 0.001203s | 0.001337s | byte equality observed |
| ip_udp.test | 10 | 0.001024s | 0.000916s | 0.001049s | byte equality observed |
| ip_udp_select.test | 10 | 0.001033s | 0.000901s | 0.001015s | byte equality observed |
| ip_unicast.test | 10 | 0.001001s | 0.000890s | 0.001006s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000993s | 0.000883s | 0.000973s | byte equality observed |
| ip_v6_only.test | 10 | 0.001036s | 0.000899s | 0.001009s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001001s | 0.000914s | 0.000987s | byte equality observed |
| is_read_buffered.test | 10 | 0.000936s | 0.000860s | 0.000894s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000942s | 0.000850s | 0.000895s | byte equality observed |
| is_write_buffered.test | 10 | 0.000948s | 0.000919s | 0.000909s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000942s | 0.000885s | 0.000898s | byte equality observed |
| prepend.test | 10 | 0.001047s | 0.000973s | 0.001017s | byte equality observed |
| prepend_select.test | 10 | 0.000997s | 0.000957s | 0.000961s | byte equality observed |
| read.test | 10 | 0.001421s | 0.001270s | 0.001383s | byte equality observed |
| read_at.test | 10 | 0.001567s | 0.001586s | 0.001533s | byte equality observed |
| read_at_select.test | 10 | 0.001544s | 0.001527s | 0.001507s | byte equality observed |
| read_select.test | 10 | 0.001378s | 0.001268s | 0.001354s | byte equality observed |
| read_until.test | 10 | 0.001132s | 0.001060s | 0.001106s | byte equality observed |
| read_until_select.test | 10 | 0.001129s | 0.001048s | 0.001123s | byte equality observed |
| recycling_allocator.test | 10 | 0.000941s | 0.000871s | 0.000951s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000926s | 0.000882s | 0.000927s | byte equality observed |
| signal_set.test | 10 | 0.000964s | 0.000900s | 0.000930s | byte equality observed |
| signal_set_select.test | 10 | 0.000954s | 0.000895s | 0.000941s | byte equality observed |
| socket_base.test | 10 | 0.001075s | 0.001000s | 0.001059s | byte equality observed |
| socket_base_select.test | 10 | 0.001036s | 0.000967s | 0.001035s | byte equality observed |
| spawn.test | 10 | 0.001130s | 0.001086s | 0.001165s | byte equality observed |
| spawn_select.test | 10 | 0.001139s | 0.001057s | 0.001124s | byte equality observed |
| static_thread_pool.test | 10 | 0.000926s | 0.000864s | 0.000936s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000917s | 0.000840s | 0.000916s | byte equality observed |
| strand.test | 1 | 0.001942s | 0.001872s | 0.001917s | byte equality observed |
| strand_select.test | 1 | 0.001575s | 0.001430s | 0.001572s | byte equality observed |
| streambuf.test | 10 | 0.000961s | 0.000938s | 0.001025s | byte equality observed |
| streambuf_select.test | 10 | 0.000954s | 0.000884s | 0.000956s | byte equality observed |
| thread_pool.test | 10 | 0.001959s | 0.001901s | 0.002031s | byte equality observed |
| thread_pool_select.test | 10 | 0.001951s | 0.001898s | 0.002044s | byte equality observed |
| write.test | 10 | 0.001409s | 0.001343s | 0.001380s | byte equality observed |
| write_at.test | 10 | 0.001438s | 0.001413s | 0.001498s | byte equality observed |
| write_at_select.test | 10 | 0.001438s | 0.001422s | 0.001496s | byte equality observed |
| write_select.test | 10 | 0.001349s | 0.001303s | 0.001400s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
