# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.935662 | 5.323096 | 5.466096 | 0.003060 | 0.003027 | 0.002906 |
| any_completion_executor_select.test | RUN | 0.950582 | 5.237785 | 6.061906 | 0.002556 | 0.003144 | 0.002578 |
| any_completion_handler.test | RUN | 1.013971 | 4.698746 | 5.044769 | 0.002334 | 0.002412 | 0.001952 |
| any_completion_handler_select.test | RUN | 1.048695 | 4.824507 | 5.245054 | 0.002000 | 0.002528 | 0.002285 |
| any_io_executor.test | RUN | 0.949607 | 5.618500 | 5.722324 | 0.002559 | 0.002812 | 0.003186 |
| any_io_executor_select.test | RUN | 0.990113 | 5.567918 | 6.292051 | 0.002517 | 0.003101 | 0.002810 |
| append.test | RUN | 0.891070 | 4.404937 | 4.468562 | 0.002309 | 0.002262 | 0.002075 |
| append_select.test | RUN | 0.877694 | 4.532198 | 4.357169 | 0.002287 | 0.002277 | 0.002296 |
| as_tuple.test | RUN | 1.101945 | 5.239226 | 6.004283 | 0.002149 | 0.002742 | 0.002427 |
| as_tuple_select.test | RUN | 1.112134 | 5.267022 | 5.864126 | 0.002019 | 0.002442 | 0.002302 |
| associated_allocator.test | LINK | 0.269405 | 0.501180 | 0.756149 | — | — | — |
| associated_allocator_select.test | LINK | 0.244584 | 0.498566 | 0.694796 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.266360 | 0.543041 | 0.759633 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.267543 | 0.550510 | 0.763591 | — | — | — |
| associated_executor.test | LINK | 0.389978 | 0.932967 | 1.261825 | — | — | — |
| associated_executor_select.test | LINK | 0.389666 | 0.910030 | 1.258883 | — | — | — |
| associated_immediate_executor.test | LINK | 0.354686 | 0.851759 | 1.122436 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.364468 | 0.820525 | 1.113297 | — | — | — |
| associator.test | LINK | 0.202146 | 0.412053 | 0.607901 | — | — | — |
| associator_select.test | LINK | 0.204357 | 0.400272 | 0.541787 | — | — | — |
| awaitable.test | LINK | 0.198323 | 0.397290 | 0.573756 | — | — | — |
| awaitable_select.test | LINK | 0.200278 | 0.395930 | 0.576117 | — | — | — |
| basic_datagram_socket.test | LINK | 0.598888 | 1.276559 | 2.266538 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.612622 | 1.339128 | 2.375329 | — | — | — |
| basic_deadline_timer.test | LINK | 0.713652 | 1.501116 | 2.697462 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.737583 | 1.550009 | 2.752654 | — | — | — |
| basic_file.test | LINK | 0.191104 | 0.395261 | 0.559608 | — | — | — |
| basic_file_select.test | LINK | 0.193046 | 0.395451 | 0.565561 | — | — | — |
| basic_random_access_file.test | LINK | 0.204891 | 0.384385 | 0.573596 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.208261 | 0.385760 | 0.558670 | — | — | — |
| basic_raw_socket.test | LINK | 0.590239 | 1.277079 | 2.342103 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.616293 | 1.314851 | 2.431544 | — | — | — |
| basic_readable_pipe.test | LINK | 0.587700 | 1.214622 | 2.025160 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.603387 | 1.285969 | 2.463401 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.616074 | 1.268797 | 2.329543 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.615201 | 1.308758 | 2.428836 | — | — | — |
| basic_signal_set.test | LINK | 0.584254 | 1.150512 | 1.741184 | — | — | — |
| basic_signal_set_select.test | LINK | 0.589144 | 1.223984 | 2.274254 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.602008 | 1.231369 | 2.285753 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.609225 | 1.299546 | 2.441581 | — | — | — |
| basic_stream_file.test | LINK | 0.195938 | 0.418561 | 0.627062 | — | — | — |
| basic_stream_file_select.test | LINK | 0.218339 | 0.418884 | 0.621262 | — | — | — |
| basic_stream_socket.test | LINK | 0.595535 | 1.299883 | 2.294576 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.594065 | 1.307053 | 2.282565 | — | — | — |
| basic_streambuf.test | LINK | 0.294903 | 0.572549 | 0.898628 | — | — | — |
| basic_streambuf_select.test | LINK | 0.311466 | 0.588932 | 0.872807 | — | — | — |
| basic_waitable_timer.test | LINK | 0.579178 | 1.186891 | 2.153255 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.570153 | 1.205450 | 2.263159 | — | — | — |
| basic_writable_pipe.test | LINK | 0.587244 | 1.218007 | 2.029465 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.609493 | 1.303015 | 2.474913 | — | — | — |
| bind_allocator.test | RUN | 0.938816 | 4.475488 | 4.905516 | 0.002573 | 0.002724 | 0.002436 |
| bind_allocator_select.test | RUN | 0.969637 | 4.528958 | 4.775133 | 0.002331 | 0.002502 | 0.002090 |
| bind_cancellation_slot.test | RUN | 0.951847 | 4.447748 | 4.906070 | 0.001735 | 0.001850 | 0.001776 |
| bind_cancellation_slot_select.test | RUN | 0.977072 | 4.547116 | 4.661907 | 0.001720 | 0.001738 | 0.001564 |
| bind_executor.test | RUN | 0.596881 | 3.168015 | 2.841967 | 0.002278 | 0.003026 | 0.002838 |
| bind_executor_select.test | RUN | 0.606875 | 3.214641 | 2.952521 | 0.002456 | 0.002408 | 0.002209 |
| bind_immediate_executor.test | RUN | 0.460007 | 2.734828 | 2.124218 | 0.001592 | 0.001690 | 0.001690 |
| bind_immediate_executor_select.test | RUN | 0.470626 | 2.656344 | 2.311746 | 0.001582 | 0.001730 | 0.001614 |
| buffer.test | RUN | 0.279152 | 1.099055 | 1.164219 | 0.001606 | 0.001603 | 0.001576 |
| buffer_select.test | RUN | 0.279306 | 1.070979 | 1.164191 | 0.001638 | 0.001637 | 0.001531 |
| buffer_registration.test | LINK | 0.222048 | 0.549153 | 0.690931 | — | — | — |
| buffer_registration_select.test | LINK | 0.225146 | 0.546744 | 0.689893 | — | — | — |
| buffered_read_stream.test | RUN | 0.934653 | 7.211038 | 7.491361 | 0.001976 | 0.002642 | 0.002809 |
| buffered_read_stream_select.test | RUN | 0.954791 | 7.344824 | 8.005621 | 0.002128 | 0.002726 | 0.002751 |
| buffered_stream.test | RUN | 1.799640 | 10.633345 | 11.525629 | 0.002794 | 0.002953 | 0.002605 |
| buffered_stream_select.test | RUN | 1.898696 | 10.716311 | 11.228456 | 0.002552 | 0.002688 | 0.002879 |
| buffered_write_stream.test | RUN | 1.718387 | 9.199180 | 10.003367 | 0.002685 | 0.003126 | 0.002805 |
| buffered_write_stream_select.test | RUN | 1.739698 | 9.336277 | 9.370156 | 0.002789 | 0.002842 | 0.002748 |
| buffers_iterator.test | RUN | 0.395422 | 0.939653 | 1.694904 | 0.002304 | 0.002180 | 0.001806 |
| buffers_iterator_select.test | RUN | 0.392414 | 0.938462 | 1.625075 | 0.002198 | 0.002150 | 0.002182 |
| cancel_after.test | RUN | 1.399658 | 7.032929 | 7.275029 | 0.004507 | 0.004649 | 0.004658 |
| cancel_after_select.test | RUN | 1.398238 | 6.994439 | 7.185079 | 0.004583 | 0.003978 | 0.004196 |
| cancel_at.test | RUN | 1.279433 | 5.963508 | 6.096618 | 0.004036 | 0.004009 | 0.003838 |
| cancel_at_select.test | RUN | 1.284276 | 5.707807 | 6.067517 | 0.003811 | 0.003943 | 0.004038 |
| cancellation_signal.test | LINK | 0.158444 | 0.329718 | 0.445378 | — | — | — |
| cancellation_signal_select.test | LINK | 0.161167 | 0.328598 | 0.457464 | — | — | — |
| cancellation_state.test | LINK | 0.261022 | 0.333339 | 0.433816 | — | — | — |
| cancellation_state_select.test | LINK | 0.257262 | 0.332654 | 0.441456 | — | — | — |
| cancellation_type.test | LINK | 0.204908 | 0.263420 | 0.342139 | — | — | — |
| cancellation_type_select.test | LINK | 0.206435 | 0.259181 | 0.354797 | — | — | — |
| co_composed.test | RUN | 0.205002 | 0.259967 | 0.349226 | 0.002056 | 0.001596 | 0.001471 |
| co_composed_select.test | RUN | 0.199735 | 0.263913 | 0.350549 | 0.001902 | 0.001670 | 0.001584 |
| co_spawn.test | LINK | 0.203850 | 0.262232 | 0.585177 | — | — | — |
| co_spawn_select.test | LINK | 0.207474 | 0.262879 | 0.603266 | — | — | — |
| completion_condition.test | LINK | 0.256825 | 0.392438 | 0.783094 | — | — | — |
| completion_condition_select.test | LINK | 0.254963 | 0.432016 | 0.797033 | — | — | — |
| compose.test | RUN | 1.140353 | 5.472164 | 6.091027 | 0.002860 | 0.002774 | 0.002686 |
| compose_select.test | RUN | 1.165472 | 5.508303 | 6.020320 | 0.002673 | 0.002745 | 0.002284 |
| composed.test | RUN | 1.044871 | 5.567757 | 6.055820 | 0.002442 | 0.002410 | 0.002248 |
| composed_select.test | RUN | 1.059417 | 5.424617 | 5.998100 | 0.002358 | 0.002356 | 0.001955 |
| config.test | RUN | 0.506464 | 3.599125 | 2.848092 | 0.002224 | 0.002448 | 0.002126 |
| config_select.test | RUN | 0.542911 | 3.855489 | 3.289402 | 0.002269 | 0.002180 | 0.002079 |
| connect.test | LINK | 1.773013 | 11.780089 | 12.450603 | — | — | — |
| connect_select.test | LINK | 1.771738 | 11.800247 | 12.743888 | — | — | — |
| connect_pipe.test | RUN | 1.015646 | 4.481884 | 4.645647 | 0.002027 | 0.002304 | 0.002380 |
| connect_pipe_select.test | RUN | 1.042510 | 4.674452 | 5.176927 | 0.002326 | 0.002355 | 0.001969 |
| consign.test | RUN | 0.844401 | 4.446119 | 4.131859 | 0.002254 | 0.002221 | 0.002258 |
| consign_select.test | RUN | 0.852832 | 4.571092 | 4.192738 | 0.002330 | 0.002137 | 0.001950 |
| coroutine.test | LINK | 0.207406 | 0.474357 | 0.642938 | — | — | — |
| coroutine_select.test | LINK | 0.225565 | 0.478338 | 0.634252 | — | — | — |
| deadline_timer.test | RUN | 1.232701 | 5.705751 | 6.158993 | 0.003874 | 0.003715 | 0.003701 |
| deadline_timer_select.test | RUN | 1.231456 | 5.653030 | 6.178769 | 0.003556 | 0.003863 | 0.003395 |
| deferred.test | RUN | 0.230266 | 0.444220 | 0.660007 | 0.002242 | 0.002084 | 0.002090 |
| deferred_select.test | RUN | 0.244021 | 0.446021 | 0.673180 | 0.002142 | 0.001970 | 0.001942 |
| detached.test | LINK | 0.255948 | 0.501054 | 0.746755 | — | — | — |
| detached_select.test | LINK | 0.248962 | 0.475679 | 0.760017 | — | — | — |
| disposition.test | RUN | 0.227898 | 1.116291 | 1.283586 | 0.001917 | 0.002296 | 0.001933 |
| disposition_select.test | RUN | 0.223402 | 1.098524 | 1.278505 | 0.001726 | 0.002444 | 0.001757 |
| error.test | RUN | 0.197060 | 1.065726 | 1.179202 | 0.001627 | 0.002204 | 0.001964 |
| error_select.test | RUN | 0.197210 | 1.087930 | 1.142020 | 0.001686 | 0.002090 | 0.002084 |
| file_base.test | LINK | 0.239644 | 0.908574 | 1.129564 | — | — | — |
| file_base_select.test | LINK | 0.243220 | 0.834070 | 1.141575 | — | — | — |
| fwd_first.test | LINK | 0.571650 | 1.308700 | 2.129086 | — | — | — |
| fwd_last.test | LINK | 0.559246 | 1.252391 | 2.088885 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.212890 | 0.522974 | 0.777925 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.211065 | 0.512180 | 0.773719 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.829097 | 4.297835 | 4.062120 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.804647 | 4.450836 | 4.033845 | — | — | — |
| generic_raw_protocol.test | LINK | 0.813931 | 4.295237 | 4.001456 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.808318 | 4.458791 | 4.020085 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.719779 | 3.643567 | 3.419791 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.714975 | 3.652669 | 3.390574 | — | — | — |
| generic_stream_protocol.test | LINK | 0.749785 | 3.946738 | 3.630123 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.767656 | 4.024503 | 3.645196 | — | — | — |
| high_resolution_timer.test | LINK | 0.351572 | 0.774586 | 1.189405 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.366604 | 0.792842 | 1.187732 | — | — | — |
| immediate.test | LINK | 0.244817 | 0.586233 | 0.711290 | — | — | — |
| immediate_select.test | LINK | 0.245537 | 0.583469 | 0.735849 | — | — | — |
| inline_executor.test | RUN | 0.304068 | 0.889637 | 1.104901 | 0.001550 | 0.001644 | 0.001511 |
| inline_executor_select.test | RUN | 0.309618 | 0.893347 | 1.082916 | 0.001578 | 0.001707 | 0.001272 |
| inline_or_executor.test | RUN | 0.471928 | 2.572480 | 2.020361 | 0.001617 | 0.001655 | 0.001577 |
| inline_or_executor_select.test | RUN | 0.486076 | 2.677928 | 2.232294 | 0.001648 | 0.001842 | 0.001514 |
| io_context.test | RUN | 0.677103 | 3.926060 | 3.467923 | 0.002631 | 0.002606 | 0.003116 |
| io_context_select.test | RUN | 0.678948 | 3.853902 | 3.441440 | 0.002589 | 0.002546 | 0.002438 |
| io_context_strand.test | RUN | 0.638113 | 3.688571 | 3.596150 | 0.002641 | 0.003208 | 0.002998 |
| io_context_strand_select.test | RUN | 0.640449 | 4.003743 | 3.601576 | 0.002573 | 0.002580 | 0.002978 |
| ip_address.test | LINK | 0.256347 | 1.230592 | 1.580223 | — | — | — |
| ip_address_select.test | LINK | 0.249028 | 1.182084 | 1.510043 | — | — | — |
| ip_address_v4.test | LINK | 0.259095 | 1.082462 | 1.026069 | — | — | — |
| ip_address_v4_select.test | LINK | 0.258762 | 0.872244 | 1.030500 | — | — | — |
| ip_address_v6.test | LINK | 0.286852 | 1.096558 | 1.261528 | — | — | — |
| ip_address_v6_select.test | LINK | 0.281884 | 1.097623 | 1.250115 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.231354 | 0.542568 | 0.806838 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.222195 | 0.534310 | 0.819528 | — | — | — |
| ip_basic_resolver.test | LINK | 0.365989 | 0.767596 | 1.222281 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.358822 | 0.800011 | 1.262318 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.126124 | 0.255418 | 0.341473 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.124417 | 0.265015 | 0.351739 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.219799 | 0.534593 | 0.812026 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.223766 | 0.526614 | 0.817434 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.215887 | 0.510080 | 0.769005 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.212146 | 0.504145 | 0.783124 | — | — | — |
| ip_host_name.test | RUN | 0.222725 | 0.672502 | 1.418224 | 0.001794 | 0.001624 | 0.002179 |
| ip_host_name_select.test | RUN | 0.225961 | 0.676999 | 1.677524 | 0.001545 | 0.001679 | 0.002106 |
| ip_icmp.test | RUN | 0.989838 | 8.298572 | 8.761574 | 0.001670 | 0.002290 | 0.001833 |
| ip_icmp_select.test | RUN | 0.998943 | 8.762364 | 8.629667 | 0.001648 | 0.002340 | 0.002138 |
| ip_multicast.test | RUN | 0.590968 | 4.709167 | 5.122493 | 0.001725 | 0.002098 | 0.002440 |
| ip_multicast_select.test | RUN | 0.597653 | 4.686577 | 5.140659 | 0.001670 | 0.002432 | 0.002263 |
| ip_resolver_query_base.test | LINK | 0.143230 | 0.431211 | 0.604546 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.147704 | 0.441828 | 0.617783 | — | — | — |
| ip_tcp.test | RUN | 1.408369 | 13.455187 | 13.116432 | 0.002352 | 0.003253 | 0.003321 |
| ip_tcp_select.test | RUN | 1.427493 | 14.069895 | 12.826302 | 0.002271 | 0.003074 | 0.003120 |
| ip_udp.test | RUN | 1.231850 | 9.711941 | 9.187252 | 0.002236 | 0.002588 | 0.002054 |
| ip_udp_select.test | RUN | 1.270603 | 9.966801 | 9.046124 | 0.002633 | 0.002448 | 0.002365 |
| ip_unicast.test | RUN | 0.877305 | 4.233768 | 4.573321 | 0.002370 | 0.002368 | 0.001979 |
| ip_unicast_select.test | RUN | 0.885830 | 4.408606 | 4.563738 | 0.002250 | 0.002469 | 0.002273 |
| ip_v6_only.test | RUN | 0.912456 | 4.464550 | 4.680514 | 0.002360 | 0.002246 | 0.002034 |
| ip_v6_only_select.test | RUN | 0.924577 | 4.599471 | 4.599300 | 0.002321 | 0.002398 | 0.001842 |
| is_read_buffered.test | RUN | 0.679991 | 1.473613 | 2.738153 | 0.001880 | 0.002283 | 0.001696 |
| is_read_buffered_select.test | RUN | 0.679634 | 1.451568 | 2.782378 | 0.001770 | 0.002221 | 0.001730 |
| is_write_buffered.test | RUN | 0.688845 | 1.459916 | 2.634496 | 0.002007 | 0.002264 | 0.001848 |
| is_write_buffered_select.test | RUN | 0.705906 | 1.417203 | 2.764890 | 0.001966 | 0.002064 | 0.002108 |
| local_basic_endpoint.test | LINK | 0.351434 | 0.799140 | 1.436067 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.359003 | 0.828515 | 1.410340 | — | — | — |
| local_connect_pair.test | LINK | 0.857206 | 4.421186 | 4.246994 | — | — | — |
| local_connect_pair_select.test | LINK | 0.873457 | 4.296320 | 4.285216 | — | — | — |
| local_datagram_protocol.test | LINK | 1.103530 | 5.635014 | 5.980793 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.124481 | 5.629270 | 5.850218 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.124105 | 5.477159 | 5.731521 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.129943 | 5.625188 | 5.728912 | — | — | — |
| local_stream_protocol.test | LINK | 1.059715 | 5.232241 | 5.701206 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.085642 | 5.256498 | 5.606469 | — | — | — |
| placeholders.test | LINK | 0.223336 | 0.422390 | 0.668282 | — | — | — |
| placeholders_select.test | LINK | 0.209945 | 0.416992 | 0.666931 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.573804 | 1.233408 | 1.918344 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.597062 | 1.310975 | 2.390742 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.576682 | 1.220982 | 1.937715 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.604117 | 1.292343 | 2.452329 | — | — | — |
| posix_descriptor_base.test | LINK | 0.237285 | 0.463703 | 0.678349 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.241032 | 0.443069 | 0.664705 | — | — | — |
| posix_stream_descriptor.test | LINK | 1.051788 | 5.397645 | 5.512942 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.064932 | 5.482746 | 5.665955 | — | — | — |
| prepend.test | RUN | 0.877170 | 4.384298 | 4.472505 | 0.002188 | 0.002458 | 0.002065 |
| prepend_select.test | RUN | 0.876616 | 4.532977 | 4.447403 | 0.001993 | 0.002180 | 0.002110 |
| random_access_file.test | LINK | 0.523057 | 1.086488 | 1.521432 | — | — | — |
| random_access_file_select.test | LINK | 0.540618 | 1.147305 | 2.097620 | — | — | — |
| read.test | RUN | 2.787791 | 27.035404 | 24.688824 | 0.002965 | 0.002970 | 0.002895 |
| read_select.test | RUN | 2.813866 | 27.268790 | 24.811335 | 0.003172 | 0.003100 | 0.003061 |
| read_at.test | RUN | 2.742043 | 38.403502 | 33.037815 | 0.003462 | 0.003724 | 0.003568 |
| read_at_select.test | RUN | 2.765827 | 38.141614 | 33.145605 | 0.003557 | 0.003699 | 0.003504 |
| read_until.test | RUN | 1.487628 | 10.341634 | 9.118911 | 0.002427 | 0.002368 | 0.002510 |
| read_until_select.test | RUN | 1.506655 | 10.235353 | 9.713667 | 0.002398 | 0.002483 | 0.002370 |
| readable_pipe.test | LINK | 0.913076 | 4.403517 | 4.342288 | — | — | — |
| readable_pipe_select.test | LINK | 0.949890 | 4.691425 | 4.800139 | — | — | — |
| recycling_allocator.test | RUN | 0.292559 | 0.694539 | 0.941796 | 0.002066 | 0.002108 | 0.001958 |
| recycling_allocator_select.test | RUN | 0.294128 | 0.694574 | 0.959418 | 0.002130 | 0.002039 | 0.001977 |
| redirect_disposition.test | LINK | 1.140086 | 6.129775 | 6.611590 | — | — | — |
| redirect_disposition_select.test | LINK | 1.151892 | 6.244223 | 6.598442 | — | — | — |
| redirect_error.test | LINK | 1.048217 | 5.175914 | 6.022970 | — | — | — |
| redirect_error_select.test | LINK | 1.065564 | 5.083664 | 5.972814 | — | — | — |
| registered_buffer.test | LINK | 0.286350 | 0.580461 | 0.900214 | — | — | — |
| registered_buffer_select.test | LINK | 0.291055 | 0.556235 | 0.880677 | — | — | — |
| signal_set.test | RUN | 0.886365 | 4.333071 | 4.036909 | 0.002179 | 0.002280 | 0.002184 |
| signal_set_select.test | RUN | 0.921827 | 4.530144 | 4.538379 | 0.002272 | 0.002272 | 0.002236 |
| signal_set_base.test | LINK | 0.238339 | 0.454582 | 0.655676 | — | — | — |
| signal_set_base_select.test | LINK | 0.240134 | 0.440326 | 0.657482 | — | — | — |
| socket_base.test | RUN | 1.067776 | 6.837710 | 6.381118 | 0.002326 | 0.002250 | 0.002503 |
| socket_base_select.test | RUN | 1.078833 | 6.587706 | 6.471123 | 0.002476 | 0.002063 | 0.002402 |
| spawn.test | RUN | 1.829324 | 10.116151 | 10.452790 | 0.002686 | 0.002520 | 0.002316 |
| spawn_select.test | RUN | 1.859219 | 10.107581 | 10.584246 | 0.002591 | 0.002521 | 0.002570 |
| static_thread_pool.test | RUN | 0.522041 | 1.056451 | 1.543087 | 0.002008 | 0.002058 | 0.002191 |
| static_thread_pool_select.test | RUN | 0.546666 | 1.140792 | 2.062196 | 0.002221 | 0.001971 | 0.002075 |
| steady_timer.test | LINK | 0.564274 | 1.180519 | 2.213352 | — | — | — |
| steady_timer_select.test | LINK | 0.565980 | 1.228474 | 2.220884 | — | — | — |
| strand.test | RUN | 1.153268 | 5.901652 | 6.309400 | 0.003294 | 0.002792 | 0.003238 |
| strand_select.test | RUN | 1.163187 | 5.858584 | 6.466442 | 0.002803 | 0.003250 | 0.003262 |
| stream_file.test | LINK | 0.526952 | 1.101129 | 1.507598 | — | — | — |
| stream_file_select.test | LINK | 0.556458 | 1.185768 | 2.019146 | — | — | — |
| streambuf.test | RUN | 0.316908 | 0.871204 | 1.132280 | 0.001620 | 0.001926 | 0.002180 |
| streambuf_select.test | RUN | 0.285050 | 0.771957 | 0.999552 | 0.001618 | 0.001583 | 0.001489 |
| system_timer.test | LINK | 0.711624 | 3.623818 | 4.329472 | — | — | — |
| system_timer_select.test | LINK | 0.714045 | 3.591187 | 3.442196 | — | — | — |
| system_context.test | LINK | 0.333626 | 0.681648 | 0.884399 | — | — | — |
| system_context_select.test | LINK | 0.351063 | 0.720916 | 1.133686 | — | — | — |
| system_executor.test | LINK | 0.427445 | 2.091799 | 1.605341 | — | — | — |
| system_executor_select.test | LINK | 0.440585 | 2.047833 | 1.826827 | — | — | — |
| this_coro.test | LINK | 0.136465 | 0.266093 | 0.346834 | — | — | — |
| this_coro_select.test | LINK | 0.129142 | 0.258621 | 0.345103 | — | — | — |
| thread_pool.test | RUN | 0.494401 | 3.780326 | 2.969773 | 0.003352 | 0.004026 | 0.003900 |
| thread_pool_select.test | RUN | 0.512298 | 3.982106 | 2.707063 | 0.003274 | 0.003555 | 0.003733 |
| time_traits.test | LINK | 0.286298 | 0.894719 | 1.320475 | — | — | — |
| time_traits_select.test | LINK | 0.287783 | 0.895105 | 1.211363 | — | — | — |
| ts_buffer.test | LINK | 0.278639 | 0.943892 | 1.283038 | — | — | — |
| ts_buffer_select.test | LINK | 0.278386 | 0.937134 | 1.271687 | — | — | — |
| ts_executor.test | LINK | 0.375814 | 1.287271 | 2.024464 | — | — | — |
| ts_executor_select.test | LINK | 0.399945 | 1.351104 | 2.476647 | — | — | — |
| ts_internet.test | LINK | 0.423323 | 1.407765 | 2.660069 | — | — | — |
| ts_internet_select.test | LINK | 0.422241 | 1.455560 | 2.683684 | — | — | — |
| ts_io_context.test | LINK | 0.330573 | 1.088728 | 1.545535 | — | — | — |
| ts_io_context_select.test | LINK | 0.359479 | 1.171764 | 2.112686 | — | — | — |
| ts_net.test | LINK | 0.498997 | 1.677655 | 3.202852 | — | — | — |
| ts_net_select.test | LINK | 0.512497 | 1.730418 | 3.306869 | — | — | — |
| ts_netfwd.test | LINK | 0.487534 | 1.686228 | 3.243291 | — | — | — |
| ts_netfwd_select.test | LINK | 0.502026 | 1.745118 | 3.331281 | — | — | — |
| ts_socket.test | LINK | 0.408933 | 1.321459 | 2.552785 | — | — | — |
| ts_socket_select.test | LINK | 0.433015 | 1.372183 | 2.611411 | — | — | — |
| ts_timer.test | LINK | 0.470993 | 1.181763 | 2.178480 | — | — | — |
| ts_timer_select.test | LINK | 0.545712 | 1.251436 | 2.216766 | — | — | — |
| use_awaitable.test | LINK | 0.198662 | 0.393443 | 0.577193 | — | — | — |
| use_awaitable_select.test | LINK | 0.215599 | 0.403543 | 0.601001 | — | — | — |
| wait_traits.test | LINK | 0.199495 | 0.410033 | 0.576314 | — | — | — |
| wait_traits_select.test | LINK | 0.206175 | 0.400559 | 0.612499 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.208096 | 0.392739 | 0.549271 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.207319 | 0.397445 | 0.601584 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.204404 | 0.410393 | 0.599656 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.204164 | 0.415846 | 0.562890 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.206670 | 0.410229 | 0.572905 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.208476 | 0.406986 | 0.606692 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.207419 | 0.411144 | 0.603860 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.209560 | 0.390933 | 0.551302 | — | — | — |
| windows_object_handle.test | LINK | 0.547832 | 1.098879 | 1.551327 | — | — | — |
| windows_object_handle_select.test | LINK | 0.555697 | 1.154814 | 2.109817 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.576526 | 1.164774 | 1.780003 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.593549 | 1.246200 | 2.256327 | — | — | — |
| windows_random_access_handle.test | LINK | 0.537471 | 1.080671 | 1.567621 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.568441 | 1.144300 | 2.077073 | — | — | — |
| windows_stream_handle.test | LINK | 0.552306 | 1.089488 | 1.622861 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.556157 | 1.173358 | 2.110580 | — | — | — |
| writable_pipe.test | LINK | 0.921604 | 4.422976 | 4.543865 | — | — | — |
| writable_pipe_select.test | LINK | 0.962469 | 4.565407 | 5.045654 | — | — | — |
| write.test | RUN | 2.812729 | 22.637296 | 24.169348 | 0.003085 | 0.002612 | 0.002900 |
| write_select.test | RUN | 2.858485 | 22.256030 | 24.548657 | 0.003018 | 0.002771 | 0.002538 |
| write_at.test | RUN | 2.866004 | 31.519745 | 31.219291 | 0.003607 | 0.003017 | 0.003177 |
| write_at_select.test | RUN | 2.864458 | 32.483182 | 31.776790 | 0.003542 | 0.003351 | 0.003381 |
| any_executor.test | RUN | 1.144058 | 10.756146 | 10.401545 | 0.003182 | 0.002938 | 0.002391 |
| blocking.test | RUN | 2.911397 | 12.728530 | 20.385089 | 0.009190 | 0.008440 | 0.008961 |
| blocking_adaptation.test | RUN | 1.464522 | 5.645266 | 9.331227 | 0.004586 | 0.004670 | 0.004734 |
| context_as.test | RUN | 0.801814 | 3.966484 | 3.159653 | 0.002476 | 0.002483 | 0.002395 |
| executor.test | RUN | 0.229535 | 0.379785 | 0.653076 | 0.002154 | 0.001940 | 0.002066 |
| inline_exception_handling.test | RUN | 2.926967 | 12.169587 | 19.368725 | 0.006231 | 0.005837 | 0.005868 |
| invocable_archetype.test | RUN | 0.205472 | 0.423319 | 0.628794 | 0.002020 | 0.002130 | 0.002235 |
| mapping.test | RUN | 2.758596 | 11.628488 | 20.656328 | 0.006379 | 0.006046 | 0.006038 |
| outstanding_work.test | RUN | 1.336509 | 5.444022 | 9.259191 | 0.005143 | 0.004432 | 0.004980 |
| prefer_only.test | RUN | 0.424576 | 2.397032 | 2.125868 | 0.002096 | 0.001940 | 0.002252 |
| relationship.test | RUN | 0.984336 | 5.372483 | 9.107641 | 0.003427 | 0.004868 | 0.003344 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.996×, 0.995× | 0.984× |
| clang | 0.992× | 0.997×, 0.988× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.002032s | 0.002030s | 0.002098s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.002050s | 0.002000s | 0.002042s | byte equality observed |
| any_completion_handler.test | 8 | 0.001565s | 0.001544s | 0.001567s | byte equality observed |
| any_completion_handler_select.test | 7 | 0.001615s | 0.001531s | 0.001534s | byte equality observed |
| any_io_executor.test | 5 | 0.002040s | 0.001974s | 0.002001s | byte equality observed |
| any_io_executor_select.test | 5 | 0.001982s | 0.001995s | 0.001944s | byte equality observed |
| append.test | 10 | 0.001498s | 0.001462s | 0.001485s | byte equality observed |
| append_select.test | 6 | 0.001446s | 0.001436s | 0.001443s | byte equality observed |
| as_tuple.test | 5 | 0.001598s | 0.001546s | 0.001569s | byte equality observed |
| as_tuple_select.test | 7 | 0.001525s | 0.001459s | 0.001430s | byte equality observed |
| bind_allocator.test | 1 | 0.001992s | 0.001941s | 0.001997s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001684s | 0.001612s | 0.001605s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001414s | 0.001350s | 0.001355s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001263s | 0.001229s | 0.001231s | byte equality observed |
| bind_executor.test | 1 | 0.001927s | 0.001775s | 0.001887s | byte equality observed |
| bind_executor_select.test | 1 | 0.002197s | 0.002133s | 0.002217s | byte equality observed |
| bind_immediate_executor.test | 9 | 0.001301s | 0.001274s | 0.001269s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001324s | 0.001333s | 0.001292s | byte equality observed |
| buffer.test | 10 | 0.001318s | 0.001318s | 0.001360s | byte equality observed |
| buffer_select.test | 10 | 0.001264s | 0.001307s | 0.001225s | byte equality observed |
| buffered_read_stream.test | 6 | 0.001720s | 0.001699s | 0.001692s | byte equality observed |
| buffered_read_stream_select.test | 9 | 0.001680s | 0.001644s | 0.001637s | byte equality observed |
| buffered_stream.test | 10 | 0.001673s | 0.001653s | 0.001629s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001661s | 0.001623s | 0.001634s | byte equality observed |
| buffered_write_stream.test | 9 | 0.001673s | 0.001665s | 0.001681s | byte equality observed |
| buffered_write_stream_select.test | 7 | 0.001677s | 0.001613s | 0.001621s | byte equality observed |
| buffers_iterator.test | 10 | 0.001256s | 0.001235s | 0.001274s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001167s | 0.001162s | 0.001183s | byte equality observed |
| cancel_after.test | 1 | 0.003890s | 0.003803s | 0.003821s | byte equality observed |
| cancel_after_select.test | 1 | 0.003427s | 0.003292s | 0.003351s | byte equality observed |
| cancel_at.test | 1 | 0.004073s | 0.003884s | 0.004135s | byte equality observed |
| cancel_at_select.test | 1 | 0.003830s | 0.003848s | 0.003862s | byte equality observed |
| co_composed.test | 10 | 0.001192s | 0.001188s | 0.001250s | byte equality observed |
| co_composed_select.test | 10 | 0.001146s | 0.001167s | 0.001189s | byte equality observed |
| compose.test | 1 | 0.002001s | 0.001993s | 0.002043s | byte equality observed |
| compose_select.test | 1 | 0.001699s | 0.001679s | 0.001664s | byte equality observed |
| composed.test | 1 | 0.002249s | 0.002239s | 0.002280s | byte equality observed |
| composed_select.test | 1 | 0.001919s | 0.001978s | 0.001956s | byte equality observed |
| config.test | 8 | 0.001303s | 0.001280s | 0.001288s | byte equality observed |
| config_select.test | 8 | 0.001334s | 0.001340s | 0.001383s | byte equality observed |
| connect_pipe.test | 10 | 0.001361s | 0.001377s | 0.001335s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001370s | 0.001368s | 0.001365s | byte equality observed |
| consign.test | 10 | 0.001382s | 0.001371s | 0.001396s | byte equality observed |
| consign_select.test | 10 | 0.001229s | 0.001256s | 0.001243s | byte equality observed |
| deadline_timer.test | 1 | 0.002782s | 0.002677s | 0.002823s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002517s | 0.002471s | 0.002523s | byte equality observed |
| deferred.test | 10 | 0.001159s | 0.001180s | 0.001184s | byte equality observed |
| deferred_select.test | 10 | 0.001127s | 0.001145s | 0.001129s | byte equality observed |
| disposition.test | 10 | 0.001166s | 0.001199s | 0.001189s | byte equality observed |
| disposition_select.test | 10 | 0.001163s | 0.001196s | 0.001188s | byte equality observed |
| error.test | 10 | 0.001131s | 0.001171s | 0.001158s | byte equality observed |
| error_select.test | 10 | 0.001149s | 0.001164s | 0.001158s | byte equality observed |
| inline_executor.test | 10 | 0.001177s | 0.001177s | 0.001172s | byte equality observed |
| inline_executor_select.test | 10 | 0.001179s | 0.001177s | 0.001159s | byte equality observed |
| inline_or_executor.test | 10 | 0.001187s | 0.001184s | 0.001143s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001183s | 0.001187s | 0.001135s | byte equality observed |
| io_context.test | 1 | 0.002188s | 0.002226s | 0.002171s | byte equality observed |
| io_context_select.test | 1 | 0.002522s | 0.002475s | 0.002497s | byte equality observed |
| io_context_strand.test | 1 | 0.002581s | 0.002516s | 0.002655s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002307s | 0.002302s | 0.002246s | byte equality observed |
| ip_host_name.test | 10 | 0.001172s | 0.001214s | 0.001177s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001124s | 0.001151s | 0.001124s | byte equality observed |
| ip_icmp.test | 10 | 0.001178s | 0.001210s | 0.001154s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001188s | 0.001190s | 0.001156s | byte equality observed |
| ip_multicast.test | 10 | 0.001277s | 0.001280s | 0.001252s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001236s | 0.001266s | 0.001246s | byte equality observed |
| ip_tcp.test | 10 | 0.001770s | 0.001788s | 0.001795s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001730s | 0.001720s | 0.001739s | byte equality observed |
| ip_udp.test | 10 | 0.001307s | 0.001360s | 0.001307s | byte equality observed |
| ip_udp_select.test | 10 | 0.001288s | 0.001409s | 0.001282s | byte equality observed |
| ip_unicast.test | 10 | 0.001264s | 0.001430s | 0.001229s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001338s | 0.001347s | 0.001236s | byte equality observed |
| ip_v6_only.test | 10 | 0.001384s | 0.001374s | 0.001236s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001378s | 0.001382s | 0.001244s | byte equality observed |
| is_read_buffered.test | 10 | 0.001294s | 0.001286s | 0.001237s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001319s | 0.001286s | 0.001306s | byte equality observed |
| is_write_buffered.test | 10 | 0.001312s | 0.001249s | 0.001325s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001279s | 0.001325s | 0.001279s | byte equality observed |
| prepend.test | 10 | 0.001355s | 0.001360s | 0.001356s | byte equality observed |
| prepend_select.test | 10 | 0.001291s | 0.001338s | 0.001303s | byte equality observed |
| read.test | 10 | 0.001792s | 0.001769s | 0.001770s | byte equality observed |
| read_at.test | 9 | 0.002191s | 0.002332s | 0.002218s | byte equality observed |
| read_at_select.test | 9 | 0.002148s | 0.002282s | 0.002219s | byte equality observed |
| read_select.test | 10 | 0.001794s | 0.001783s | 0.001750s | byte equality observed |
| read_until.test | 10 | 0.001486s | 0.001486s | 0.001490s | byte equality observed |
| read_until_select.test | 10 | 0.001544s | 0.001523s | 0.001478s | byte equality observed |
| recycling_allocator.test | 10 | 0.001257s | 0.001280s | 0.001239s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001255s | 0.001285s | 0.001271s | byte equality observed |
| signal_set.test | 10 | 0.001280s | 0.001336s | 0.001238s | byte equality observed |
| signal_set_select.test | 10 | 0.001283s | 0.001311s | 0.001265s | byte equality observed |
| socket_base.test | 10 | 0.001434s | 0.001434s | 0.001404s | byte equality observed |
| socket_base_select.test | 10 | 0.001369s | 0.001408s | 0.001428s | byte equality observed |
| spawn.test | 10 | 0.001525s | 0.001538s | 0.001519s | byte equality observed |
| spawn_select.test | 10 | 0.001467s | 0.001523s | 0.001509s | byte equality observed |
| static_thread_pool.test | 10 | 0.001244s | 0.001259s | 0.001219s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001193s | 0.001203s | 0.001216s | byte equality observed |
| strand.test | 1 | 0.002401s | 0.002393s | 0.002403s | byte equality observed |
| strand_select.test | 1 | 0.001919s | 0.002020s | 0.002010s | byte equality observed |
| streambuf.test | 10 | 0.001263s | 0.001285s | 0.001263s | byte equality observed |
| streambuf_select.test | 10 | 0.001301s | 0.001273s | 0.001295s | byte equality observed |
| thread_pool.test | 8 | 0.003025s | 0.002999s | 0.003007s | byte equality observed |
| thread_pool_select.test | 8 | 0.003043s | 0.002970s | 0.002990s | byte equality observed |
| write.test | 10 | 0.001867s | 0.001854s | 0.001825s | byte equality observed |
| write_at.test | 10 | 0.001978s | 0.002015s | 0.001928s | byte equality observed |
| write_at_select.test | 10 | 0.002002s | 0.002037s | 0.001907s | byte equality observed |
| write_select.test | 10 | 0.001839s | 0.001813s | 0.001838s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
