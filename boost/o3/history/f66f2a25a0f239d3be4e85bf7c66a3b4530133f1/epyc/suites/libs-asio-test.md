# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.620334 | 3.704003 | 3.553099 | 0.002270 | 0.002144 | 0.002470 |
| any_completion_executor_select.test | RUN | 0.629573 | 3.704257 | 3.835878 | 0.002506 | 0.002120 | 0.002278 |
| any_completion_handler.test | RUN | 0.730576 | 3.336055 | 3.225310 | 0.001845 | 0.001903 | 0.001794 |
| any_completion_handler_select.test | RUN | 0.727464 | 3.448008 | 3.494739 | 0.001943 | 0.001976 | 0.002056 |
| any_io_executor.test | RUN | 0.650773 | 4.004462 | 3.924217 | 0.001942 | 0.002240 | 0.002218 |
| any_io_executor_select.test | RUN | 0.659963 | 3.862685 | 4.053875 | 0.002257 | 0.002163 | 0.002370 |
| append.test | RUN | 0.600339 | 3.117016 | 2.860966 | 0.001578 | 0.001864 | 0.002010 |
| append_select.test | RUN | 0.603663 | 3.186591 | 2.946071 | 0.001929 | 0.001811 | 0.001829 |
| as_tuple.test | RUN | 0.772088 | 3.851607 | 4.091508 | 0.001964 | 0.001939 | 0.001901 |
| as_tuple_select.test | RUN | 0.792489 | 3.799935 | 4.005557 | 0.001724 | 0.001787 | 0.001895 |
| associated_allocator.test | LINK | 0.187062 | 0.328721 | 0.469792 | — | — | — |
| associated_allocator_select.test | LINK | 0.177201 | 0.331404 | 0.478848 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.187978 | 0.359298 | 0.520568 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.190766 | 0.361323 | 0.515225 | — | — | — |
| associated_executor.test | LINK | 0.281843 | 0.625826 | 0.862714 | — | — | — |
| associated_executor_select.test | LINK | 0.284014 | 0.634538 | 0.835606 | — | — | — |
| associated_immediate_executor.test | LINK | 0.252425 | 0.575062 | 0.731117 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.254570 | 0.582130 | 0.695787 | — | — | — |
| associator.test | LINK | 0.143330 | 0.277036 | 0.397021 | — | — | — |
| associator_select.test | LINK | 0.141311 | 0.277346 | 0.368338 | — | — | — |
| awaitable.test | LINK | 0.142096 | 0.280749 | 0.374648 | — | — | — |
| awaitable_select.test | LINK | 0.143450 | 0.276677 | 0.392779 | — | — | — |
| basic_datagram_socket.test | LINK | 0.427868 | 0.865552 | 1.452547 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.446708 | 0.885745 | 1.477066 | — | — | — |
| basic_deadline_timer.test | LINK | 0.507895 | 1.041239 | 1.641818 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.508713 | 1.066660 | 1.660683 | — | — | — |
| basic_file.test | LINK | 0.145067 | 0.287879 | 0.388384 | — | — | — |
| basic_file_select.test | LINK | 0.141708 | 0.276860 | 0.382745 | — | — | — |
| basic_random_access_file.test | LINK | 0.141996 | 0.271240 | 0.359111 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.144246 | 0.273941 | 0.390362 | — | — | — |
| basic_raw_socket.test | LINK | 0.420509 | 0.878283 | 1.442291 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.432571 | 0.889462 | 1.498044 | — | — | — |
| basic_readable_pipe.test | LINK | 0.418750 | 0.838221 | 1.258014 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.431482 | 0.886464 | 1.533260 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.416348 | 0.884245 | 1.439214 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.438336 | 0.917793 | 1.479458 | — | — | — |
| basic_signal_set.test | LINK | 0.388506 | 0.812377 | 1.157268 | — | — | — |
| basic_signal_set_select.test | LINK | 0.419586 | 0.869909 | 1.406986 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.431894 | 0.881642 | 1.418339 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.433659 | 0.906705 | 1.452444 | — | — | — |
| basic_stream_file.test | LINK | 0.145365 | 0.292631 | 0.399940 | — | — | — |
| basic_stream_file_select.test | LINK | 0.148729 | 0.291404 | 0.399286 | — | — | — |
| basic_stream_socket.test | LINK | 0.429431 | 0.880592 | 1.447472 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.440190 | 0.893259 | 1.454231 | — | — | — |
| basic_streambuf.test | LINK | 0.212054 | 0.424588 | 0.585476 | — | — | — |
| basic_streambuf_select.test | LINK | 0.218270 | 0.419254 | 0.583173 | — | — | — |
| basic_waitable_timer.test | LINK | 0.403996 | 0.829201 | 1.348645 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.404773 | 0.859225 | 1.401801 | — | — | — |
| basic_writable_pipe.test | LINK | 0.419405 | 0.831591 | 1.272943 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.429232 | 0.906262 | 1.551212 | — | — | — |
| bind_allocator.test | RUN | 0.649476 | 3.206474 | 3.267005 | 0.002324 | 0.002210 | 0.001996 |
| bind_allocator_select.test | RUN | 0.655864 | 3.245208 | 3.201097 | 0.002112 | 0.002020 | 0.002172 |
| bind_cancellation_slot.test | RUN | 0.659421 | 3.263763 | 3.257587 | 0.001479 | 0.001565 | 0.001506 |
| bind_cancellation_slot_select.test | RUN | 0.659569 | 3.256221 | 3.126194 | 0.001404 | 0.001466 | 0.001437 |
| bind_executor.test | RUN | 0.437019 | 2.249189 | 1.990381 | 0.002145 | 0.002092 | 0.002088 |
| bind_executor_select.test | RUN | 0.445618 | 2.289472 | 1.968124 | 0.001986 | 0.001966 | 0.001988 |
| bind_immediate_executor.test | RUN | 0.341503 | 1.858305 | 1.241375 | 0.001380 | 0.001423 | 0.001382 |
| bind_immediate_executor_select.test | RUN | 0.353841 | 1.831947 | 1.371005 | 0.001362 | 0.001440 | 0.001380 |
| buffer.test | RUN | 0.210716 | 0.779088 | 0.776432 | 0.001357 | 0.001387 | 0.001380 |
| buffer_select.test | RUN | 0.206740 | 0.781943 | 0.769965 | 0.001414 | 0.001387 | 0.001365 |
| buffer_registration.test | LINK | 0.173208 | 0.399088 | 0.459620 | — | — | — |
| buffer_registration_select.test | LINK | 0.174115 | 0.403711 | 0.451324 | — | — | — |
| buffered_read_stream.test | RUN | 0.712013 | 4.928009 | 4.809379 | 0.001740 | 0.002359 | 0.002164 |
| buffered_read_stream_select.test | RUN | 0.726111 | 5.125885 | 4.556902 | 0.001746 | 0.002260 | 0.002272 |
| buffered_stream.test | RUN | 1.086189 | 7.748405 | 7.867721 | 0.002449 | 0.002440 | 0.002228 |
| buffered_stream_select.test | RUN | 1.109238 | 7.774440 | 7.624814 | 0.002370 | 0.002310 | 0.002316 |
| buffered_write_stream.test | RUN | 1.186567 | 6.655561 | 6.804615 | 0.002280 | 0.002405 | 0.002458 |
| buffered_write_stream_select.test | RUN | 1.199474 | 6.746481 | 6.482424 | 0.002410 | 0.002312 | 0.002394 |
| buffers_iterator.test | RUN | 0.271655 | 0.634271 | 1.093907 | 0.001796 | 0.001959 | 0.001767 |
| buffers_iterator_select.test | RUN | 0.269178 | 0.648113 | 1.087444 | 0.001726 | 0.001748 | 0.001763 |
| cancel_after.test | RUN | 0.983071 | 5.187722 | 4.984224 | 0.003507 | 0.003823 | 0.004136 |
| cancel_after_select.test | RUN | 0.986929 | 5.223589 | 4.958292 | 0.003257 | 0.003852 | 0.003907 |
| cancel_at.test | RUN | 0.971178 | 4.676097 | 4.689103 | 0.003641 | 0.003481 | 0.003718 |
| cancel_at_select.test | RUN | 0.937056 | 4.506318 | 4.637245 | 0.003181 | 0.003103 | 0.003286 |
| cancellation_signal.test | LINK | 0.127688 | 0.239840 | 0.297635 | — | — | — |
| cancellation_signal_select.test | LINK | 0.168855 | 0.245226 | 0.300306 | — | — | — |
| cancellation_state.test | LINK | 0.188264 | 0.240729 | 0.322904 | — | — | — |
| cancellation_state_select.test | LINK | 0.184884 | 0.239977 | 0.402647 | — | — | — |
| cancellation_type.test | LINK | 0.145946 | 0.188593 | 0.381191 | — | — | — |
| cancellation_type_select.test | LINK | 0.147447 | 0.189154 | 0.392194 | — | — | — |
| co_composed.test | RUN | 0.143491 | 0.192361 | 0.391054 | 0.001553 | 0.001538 | 0.001409 |
| co_composed_select.test | RUN | 0.138198 | 0.270695 | 0.378629 | 0.001574 | 0.001523 | 0.001691 |
| co_spawn.test | LINK | 0.143912 | 0.273441 | 0.378168 | — | — | — |
| co_spawn_select.test | LINK | 0.146011 | 0.188231 | 0.393933 | — | — | — |
| completion_condition.test | LINK | 0.182152 | 0.427137 | 0.510141 | — | — | — |
| completion_condition_select.test | LINK | 0.185051 | 0.424681 | 0.518635 | — | — | — |
| compose.test | RUN | 0.802713 | 3.968585 | 4.082841 | 0.002308 | 0.001776 | 0.002434 |
| compose_select.test | RUN | 0.798390 | 3.924069 | 4.027253 | 0.002308 | 0.002185 | 0.002308 |
| composed.test | RUN | 0.753992 | 3.845439 | 4.003248 | 0.002033 | 0.001991 | 0.001938 |
| composed_select.test | RUN | 0.770773 | 3.810319 | 3.916733 | 0.001784 | 0.001634 | 0.001905 |
| config.test | RUN | 0.376130 | 2.476015 | 1.745796 | 0.001839 | 0.001830 | 0.001910 |
| config_select.test | RUN | 0.456715 | 2.592108 | 2.141978 | 0.001922 | 0.001896 | 0.001898 |
| connect.test | LINK | 1.187440 | 8.353482 | 8.529357 | — | — | — |
| connect_select.test | LINK | 1.238681 | 8.397157 | 8.474231 | — | — | — |
| connect_pipe.test | RUN | 0.710085 | 3.206326 | 3.140554 | 0.001838 | 0.001941 | 0.001931 |
| connect_pipe_select.test | RUN | 0.712373 | 3.321720 | 3.361559 | 0.001596 | 0.001950 | 0.001845 |
| consign.test | RUN | 0.593535 | 3.096028 | 2.819063 | 0.001890 | 0.001750 | 0.001830 |
| consign_select.test | RUN | 0.608157 | 3.152801 | 2.769233 | 0.001830 | 0.001754 | 0.001884 |
| coroutine.test | LINK | 0.149991 | 0.328266 | 0.422124 | — | — | — |
| coroutine_select.test | LINK | 0.160093 | 0.314967 | 0.430824 | — | — | — |
| deadline_timer.test | RUN | 0.872575 | 4.107838 | 4.030588 | 0.003372 | 0.003287 | 0.003282 |
| deadline_timer_select.test | RUN | 0.894810 | 4.087648 | 4.066200 | 0.003054 | 0.002795 | 0.002864 |
| deferred.test | RUN | 0.160155 | 0.292514 | 0.435298 | 0.001714 | 0.001844 | 0.001731 |
| deferred_select.test | RUN | 0.157444 | 0.315935 | 0.432452 | 0.001584 | 0.001923 | 0.001727 |
| detached.test | LINK | 0.176388 | 0.346251 | 0.484493 | — | — | — |
| detached_select.test | LINK | 0.178408 | 0.342040 | 0.475348 | — | — | — |
| disposition.test | RUN | 0.164266 | 0.798236 | 0.850445 | 0.001385 | 0.001845 | 0.001880 |
| disposition_select.test | RUN | 0.162299 | 0.795502 | 0.847837 | 0.001403 | 0.001806 | 0.001912 |
| error.test | RUN | 0.149686 | 0.763510 | 0.764394 | 0.001485 | 0.001899 | 0.001760 |
| error_select.test | RUN | 0.150627 | 0.763897 | 0.728655 | 0.001346 | 0.001748 | 0.001659 |
| file_base.test | LINK | 0.186328 | 0.643635 | 0.792352 | — | — | — |
| file_base_select.test | LINK | 0.188356 | 0.638983 | 0.631732 | — | — | — |
| fwd_first.test | LINK | 0.422028 | 1.003815 | 1.434839 | — | — | — |
| fwd_last.test | LINK | 0.425869 | 0.927643 | 1.418285 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.164460 | 0.370761 | 0.510084 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.165602 | 0.373549 | 0.515589 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.611841 | 3.194423 | 2.775210 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.608943 | 3.311848 | 2.754637 | — | — | — |
| generic_raw_protocol.test | LINK | 0.609592 | 3.194945 | 2.779714 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.606348 | 3.318472 | 2.767782 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.541034 | 2.733014 | 2.385013 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.539078 | 2.787117 | 2.362479 | — | — | — |
| generic_stream_protocol.test | LINK | 0.568755 | 2.954897 | 2.555649 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.573429 | 3.050415 | 2.574141 | — | — | — |
| high_resolution_timer.test | LINK | 0.274996 | 0.566799 | 0.796430 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.278404 | 0.582709 | 0.816301 | — | — | — |
| immediate.test | LINK | 0.237488 | 0.430787 | 0.503755 | — | — | — |
| immediate_select.test | LINK | 0.226694 | 0.433743 | 0.499828 | — | — | — |
| inline_executor.test | RUN | 0.227746 | 0.669110 | 0.756075 | 0.001359 | 0.001447 | 0.001374 |
| inline_executor_select.test | RUN | 0.229550 | 0.672377 | 0.748027 | 0.001401 | 0.001482 | 0.001442 |
| inline_or_executor.test | RUN | 0.359410 | 1.942774 | 1.419195 | 0.001387 | 0.001406 | 0.001387 |
| inline_or_executor_select.test | RUN | 0.370628 | 1.996347 | 1.563213 | 0.001446 | 0.001426 | 0.001368 |
| io_context.test | RUN | 0.500032 | 2.879013 | 2.454142 | 0.002365 | 0.002296 | 0.002211 |
| io_context_select.test | RUN | 0.515335 | 2.863160 | 2.435503 | 0.002173 | 0.002258 | 0.001995 |
| io_context_strand.test | RUN | 0.484337 | 2.437863 | 2.145880 | 0.002248 | 0.002256 | 0.002290 |
| io_context_strand_select.test | RUN | 0.487360 | 2.423841 | 2.135270 | 0.002118 | 0.002024 | 0.002039 |
| ip_address.test | LINK | 0.192701 | 0.578067 | 0.626716 | — | — | — |
| ip_address_select.test | LINK | 0.197382 | 0.584336 | 0.633694 | — | — | — |
| ip_address_v4.test | LINK | 0.198732 | 0.615624 | 0.684463 | — | — | — |
| ip_address_v4_select.test | LINK | 0.198831 | 0.607252 | 0.689656 | — | — | — |
| ip_address_v6.test | LINK | 0.220288 | 0.796459 | 0.830651 | — | — | — |
| ip_address_v6_select.test | LINK | 0.218960 | 0.788635 | 0.842248 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.174359 | 0.394139 | 0.542807 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.176427 | 0.391771 | 0.538211 | — | — | — |
| ip_basic_resolver.test | LINK | 0.276101 | 0.564523 | 0.815179 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.280872 | 0.574802 | 0.874543 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.099825 | 0.190960 | 0.295409 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.098342 | 0.188685 | 0.362780 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.172709 | 0.385435 | 0.891384 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.175600 | 0.381979 | 0.887655 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.167746 | 0.370088 | 0.879088 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.167178 | 0.368711 | 0.850173 | — | — | — |
| ip_host_name.test | RUN | 0.176712 | 0.635733 | 0.960681 | 0.001269 | 0.001541 | 0.001657 |
| ip_host_name_select.test | RUN | 0.176544 | 0.502286 | 0.998818 | 0.001354 | 0.001840 | 0.001678 |
| ip_icmp.test | RUN | 0.737519 | 6.628681 | 5.967107 | 0.001331 | 0.001921 | 0.001499 |
| ip_icmp_select.test | RUN | 0.734527 | 6.833751 | 5.839299 | 0.001404 | 0.001820 | 0.001677 |
| ip_multicast.test | RUN | 0.448063 | 3.338180 | 3.395404 | 0.001441 | 0.001915 | 0.001988 |
| ip_multicast_select.test | RUN | 0.461600 | 3.311297 | 3.350874 | 0.001520 | 0.001491 | 0.001758 |
| ip_resolver_query_base.test | LINK | 0.116251 | 0.306866 | 0.389430 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.118656 | 0.305108 | 0.396803 | — | — | — |
| ip_tcp.test | RUN | 1.035509 | 9.718938 | 8.987511 | 0.001892 | 0.002680 | 0.002714 |
| ip_tcp_select.test | RUN | 1.044922 | 10.031836 | 8.765341 | 0.001914 | 0.002456 | 0.002272 |
| ip_udp.test | RUN | 0.770137 | 7.034617 | 6.257433 | 0.001537 | 0.002040 | 0.002062 |
| ip_udp_select.test | RUN | 0.770775 | 7.135369 | 6.081767 | 0.001504 | 0.001945 | 0.001787 |
| ip_unicast.test | RUN | 0.415706 | 3.059029 | 2.993083 | 0.001483 | 0.001904 | 0.001891 |
| ip_unicast_select.test | RUN | 0.420966 | 3.075168 | 3.007195 | 0.001408 | 0.001963 | 0.001926 |
| ip_v6_only.test | RUN | 0.429898 | 3.174325 | 3.099670 | 0.001470 | 0.002026 | 0.001838 |
| ip_v6_only_select.test | RUN | 0.440028 | 3.260475 | 3.048812 | 0.001437 | 0.001892 | 0.001871 |
| is_read_buffered.test | RUN | 0.317083 | 0.980435 | 1.672874 | 0.001385 | 0.001782 | 0.001443 |
| is_read_buffered_select.test | RUN | 0.328896 | 1.019307 | 1.678505 | 0.001324 | 0.001820 | 0.001857 |
| is_write_buffered.test | RUN | 0.317123 | 1.019429 | 1.638475 | 0.001403 | 0.001642 | 0.001855 |
| is_write_buffered_select.test | RUN | 0.323078 | 0.993164 | 1.683514 | 0.001338 | 0.001608 | 0.001824 |
| local_basic_endpoint.test | LINK | 0.167482 | 0.569905 | 0.905458 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.168376 | 0.559161 | 0.903039 | — | — | — |
| local_connect_pair.test | LINK | 0.404125 | 3.079938 | 2.854908 | — | — | — |
| local_connect_pair_select.test | LINK | 0.406642 | 3.082810 | 2.836711 | — | — | — |
| local_datagram_protocol.test | LINK | 0.523706 | 4.005081 | 3.980725 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.543193 | 4.075483 | 3.898180 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.645020 | 3.942821 | 3.924570 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.766927 | 4.033385 | 3.897091 | — | — | — |
| local_stream_protocol.test | LINK | 0.757052 | 3.795041 | 3.724768 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.776934 | 3.783579 | 3.707168 | — | — | — |
| placeholders.test | LINK | 0.159030 | 0.309378 | 0.426046 | — | — | — |
| placeholders_select.test | LINK | 0.153908 | 0.308566 | 0.437657 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.412104 | 0.827249 | 1.200920 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.427331 | 0.878139 | 1.538775 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.412593 | 0.866781 | 1.245710 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.439293 | 0.878173 | 1.490601 | — | — | — |
| posix_descriptor_base.test | LINK | 0.171692 | 0.309857 | 0.433686 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.177915 | 0.324089 | 0.397411 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.771344 | 3.807168 | 3.699591 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.785016 | 3.866564 | 3.738535 | — | — | — |
| prepend.test | RUN | 0.622872 | 3.123857 | 2.940720 | 0.001732 | 0.001878 | 0.001810 |
| prepend_select.test | RUN | 0.634723 | 3.184889 | 2.924729 | 0.001661 | 0.001804 | 0.001780 |
| random_access_file.test | LINK | 0.372434 | 0.758458 | 0.988088 | — | — | — |
| random_access_file_select.test | LINK | 0.388669 | 0.808361 | 1.295260 | — | — | — |
| read.test | RUN | 1.808652 | 19.297534 | 16.851344 | 0.002518 | 0.002157 | 0.002397 |
| read_select.test | RUN | 1.831218 | 19.199840 | 16.966854 | 0.002512 | 0.002423 | 0.002534 |
| read_at.test | RUN | 1.828532 | 27.082022 | 23.142417 | 0.002956 | 0.003064 | 0.002874 |
| read_at_select.test | RUN | 1.850259 | 26.896693 | 23.290285 | 0.002911 | 0.003174 | 0.002861 |
| read_until.test | RUN | 0.960043 | 7.386175 | 5.978544 | 0.002128 | 0.002054 | 0.002018 |
| read_until_select.test | RUN | 0.976301 | 7.429618 | 6.171876 | 0.001832 | 0.002124 | 0.002108 |
| readable_pipe.test | LINK | 0.635032 | 3.159002 | 2.861566 | — | — | — |
| readable_pipe_select.test | LINK | 0.651704 | 3.350375 | 3.042583 | — | — | — |
| recycling_allocator.test | RUN | 0.209529 | 0.494155 | 0.614177 | 0.001758 | 0.001784 | 0.001426 |
| recycling_allocator_select.test | RUN | 0.210717 | 0.483292 | 0.580045 | 0.001810 | 0.001736 | 0.001837 |
| redirect_disposition.test | LINK | 0.807213 | 4.472887 | 4.447190 | — | — | — |
| redirect_disposition_select.test | LINK | 0.827288 | 4.441128 | 4.427490 | — | — | — |
| redirect_error.test | LINK | 0.738440 | 3.761002 | 3.866988 | — | — | — |
| redirect_error_select.test | LINK | 0.748863 | 3.726059 | 3.904084 | — | — | — |
| registered_buffer.test | LINK | 0.203001 | 0.395964 | 0.569951 | — | — | — |
| registered_buffer_select.test | LINK | 0.207669 | 0.399692 | 0.532688 | — | — | — |
| signal_set.test | RUN | 0.597450 | 3.109947 | 2.630631 | 0.001701 | 0.001740 | 0.001776 |
| signal_set_select.test | RUN | 0.623713 | 3.215209 | 3.030026 | 0.001837 | 0.001758 | 0.001776 |
| signal_set_base.test | LINK | 0.169112 | 0.331153 | 0.421337 | — | — | — |
| signal_set_base_select.test | LINK | 0.173678 | 0.305753 | 0.422202 | — | — | — |
| socket_base.test | RUN | 0.742351 | 4.599522 | 4.249975 | 0.002142 | 0.002036 | 0.002072 |
| socket_base_select.test | RUN | 0.754510 | 4.489893 | 4.161155 | 0.002152 | 0.001954 | 0.001982 |
| spawn.test | RUN | 1.231378 | 7.451057 | 7.036519 | 0.002176 | 0.001980 | 0.002194 |
| spawn_select.test | RUN | 1.231859 | 7.435821 | 7.003943 | 0.002314 | 0.001955 | 0.002114 |
| static_thread_pool.test | RUN | 0.371560 | 0.716345 | 0.968287 | 0.001781 | 0.001833 | 0.001748 |
| static_thread_pool_select.test | RUN | 0.384224 | 0.781077 | 1.257312 | 0.001808 | 0.001664 | 0.001865 |
| steady_timer.test | LINK | 0.415550 | 0.823437 | 1.362746 | — | — | — |
| steady_timer_select.test | LINK | 0.415751 | 0.862222 | 1.393218 | — | — | — |
| strand.test | RUN | 0.783268 | 4.219334 | 4.288714 | 0.002589 | 0.002641 | 0.002660 |
| strand_select.test | RUN | 0.790229 | 4.210337 | 4.135359 | 0.002356 | 0.002692 | 0.002166 |
| stream_file.test | LINK | 0.391993 | 0.761924 | 1.026563 | — | — | — |
| stream_file_select.test | LINK | 0.404164 | 0.808800 | 1.295128 | — | — | — |
| streambuf.test | RUN | 0.192038 | 0.562485 | 0.745625 | 0.001336 | 0.001365 | 0.001778 |
| streambuf_select.test | RUN | 0.159064 | 0.592411 | 0.706614 | 0.001408 | 0.001384 | 0.001822 |
| system_timer.test | LINK | 0.508940 | 2.757841 | 2.693073 | — | — | — |
| system_timer_select.test | LINK | 0.516151 | 2.707481 | 2.436155 | — | — | — |
| system_context.test | LINK | 0.244421 | 0.499568 | 0.602314 | — | — | — |
| system_context_select.test | LINK | 0.255605 | 0.529510 | 0.745065 | — | — | — |
| system_executor.test | LINK | 0.317117 | 1.575537 | 1.137939 | — | — | — |
| system_executor_select.test | LINK | 0.332408 | 1.525991 | 1.284578 | — | — | — |
| this_coro.test | LINK | 0.099094 | 0.191083 | 0.233880 | — | — | — |
| this_coro_select.test | LINK | 0.101173 | 0.189820 | 0.240924 | — | — | — |
| thread_pool.test | RUN | 0.368874 | 2.009421 | 1.459860 | 0.002527 | 0.002614 | 0.002613 |
| thread_pool_select.test | RUN | 0.382036 | 2.014193 | 1.616646 | 0.002474 | 0.002634 | 0.002590 |
| time_traits.test | LINK | 0.219381 | 0.583600 | 0.472545 | — | — | — |
| time_traits_select.test | LINK | 0.220068 | 0.581454 | 0.480961 | — | — | — |
| ts_buffer.test | LINK | 0.211066 | 0.590530 | 0.506842 | — | — | — |
| ts_buffer_select.test | LINK | 0.212039 | 0.653992 | 0.601433 | — | — | — |
| ts_executor.test | LINK | 0.283657 | 0.901187 | 1.167491 | — | — | — |
| ts_executor_select.test | LINK | 0.301544 | 0.958563 | 1.553897 | — | — | — |
| ts_internet.test | LINK | 0.313264 | 0.976996 | 1.621914 | — | — | — |
| ts_internet_select.test | LINK | 0.320522 | 1.024114 | 1.660568 | — | — | — |
| ts_io_context.test | LINK | 0.250427 | 0.748428 | 0.975671 | — | — | — |
| ts_io_context_select.test | LINK | 0.261398 | 0.793869 | 1.275710 | — | — | — |
| ts_net.test | LINK | 0.376356 | 1.185686 | 1.998875 | — | — | — |
| ts_net_select.test | LINK | 0.384951 | 1.203622 | 2.057577 | — | — | — |
| ts_netfwd.test | LINK | 0.378240 | 1.191097 | 1.990671 | — | — | — |
| ts_netfwd_select.test | LINK | 0.387667 | 1.213312 | 2.070105 | — | — | — |
| ts_socket.test | LINK | 0.313988 | 0.939304 | 1.548428 | — | — | — |
| ts_socket_select.test | LINK | 0.317285 | 0.955805 | 1.590950 | — | — | — |
| ts_timer.test | LINK | 0.273852 | 0.815446 | 1.369455 | — | — | — |
| ts_timer_select.test | LINK | 0.274180 | 0.857070 | 1.386028 | — | — | — |
| use_awaitable.test | LINK | 0.096777 | 0.292161 | 0.383735 | — | — | — |
| use_awaitable_select.test | LINK | 0.099673 | 0.294840 | 0.384217 | — | — | — |
| wait_traits.test | LINK | 0.101951 | 0.281634 | 0.402144 | — | — | — |
| wait_traits_select.test | LINK | 0.098172 | 0.283595 | 0.388087 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.100492 | 0.281271 | 0.386826 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.097379 | 0.288561 | 0.369522 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.097688 | 0.272473 | 0.379667 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.096436 | 0.276331 | 0.385860 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.096326 | 0.276536 | 0.387143 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.097187 | 0.279866 | 0.362840 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.097804 | 0.279540 | 0.375063 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.097261 | 0.280488 | 0.394092 | — | — | — |
| windows_object_handle.test | LINK | 0.297306 | 0.760807 | 0.998963 | — | — | — |
| windows_object_handle_select.test | LINK | 0.377929 | 0.806806 | 1.276852 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.391290 | 0.808427 | 1.134284 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.408981 | 0.861694 | 1.391082 | — | — | — |
| windows_random_access_handle.test | LINK | 0.380665 | 0.760629 | 0.992908 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.394484 | 0.799716 | 1.282279 | — | — | — |
| windows_stream_handle.test | LINK | 0.379266 | 0.762125 | 1.039808 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.392572 | 0.813058 | 1.274210 | — | — | — |
| writable_pipe.test | LINK | 0.629925 | 3.146242 | 3.031226 | — | — | — |
| writable_pipe_select.test | LINK | 0.667940 | 3.272412 | 3.234952 | — | — | — |
| write.test | RUN | 1.808556 | 16.151505 | 16.731948 | 0.002548 | 0.002498 | 0.002514 |
| write_select.test | RUN | 1.813844 | 16.186765 | 16.895655 | 0.002608 | 0.002532 | 0.002282 |
| write_at.test | RUN | 1.879399 | 23.304896 | 21.450711 | 0.002768 | 0.002774 | 0.002738 |
| write_at_select.test | RUN | 1.877429 | 22.828967 | 21.851062 | 0.002501 | 0.002635 | 0.002790 |
| any_executor.test | RUN | 0.780521 | 7.407130 | 6.533810 | 0.002490 | 0.002328 | 0.002541 |
| blocking.test | RUN | 1.942999 | 9.331230 | 13.584743 | 0.007442 | 0.007262 | 0.007537 |
| blocking_adaptation.test | RUN | 1.023822 | 4.031054 | 6.215912 | 0.004261 | 0.004185 | 0.004150 |
| context_as.test | RUN | 0.505964 | 2.884215 | 2.110458 | 0.001933 | 0.002112 | 0.001915 |
| executor.test | RUN | 0.144570 | 0.307795 | 0.411742 | 0.001845 | 0.001852 | 0.001726 |
| inline_exception_handling.test | RUN | 2.002287 | 9.189982 | 13.497377 | 0.007015 | 0.005122 | 0.005050 |
| invocable_archetype.test | RUN | 0.157343 | 0.299199 | 0.396992 | 0.001828 | 0.001822 | 0.001781 |
| mapping.test | RUN | 1.852066 | 8.588217 | 13.567376 | 0.005161 | 0.005222 | 0.005180 |
| outstanding_work.test | RUN | 0.894206 | 3.821661 | 6.078867 | 0.004245 | 0.004140 | 0.004198 |
| prefer_only.test | RUN | 0.292659 | 1.482577 | 1.375076 | 0.001910 | 0.001907 | 0.001814 |
| relationship.test | RUN | 0.670877 | 3.924528 | 4.776979 | 0.002942 | 0.004016 | 0.002932 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.992×, 0.998× | 1.001× |
| clang | 0.990× | 0.992×, 0.989× | 1.016× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001570s | 0.001519s | 0.001570s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001567s | 0.001541s | 0.001569s | byte equality observed |
| any_completion_handler.test | 10 | 0.001242s | 0.001226s | 0.001233s | byte equality observed |
| any_completion_handler_select.test | 8 | 0.001255s | 0.001220s | 0.001217s | byte equality observed |
| any_io_executor.test | 5 | 0.001539s | 0.001528s | 0.001520s | byte equality observed |
| any_io_executor_select.test | 4 | 0.001552s | 0.001540s | 0.001525s | byte equality observed |
| append.test | 10 | 0.001183s | 0.001169s | 0.001171s | byte equality observed |
| append_select.test | 8 | 0.001156s | 0.001132s | 0.001150s | byte equality observed |
| as_tuple.test | 10 | 0.001259s | 0.001257s | 0.001239s | byte equality observed |
| as_tuple_select.test | 7 | 0.001199s | 0.001220s | 0.001185s | byte equality observed |
| bind_allocator.test | 1 | 0.001654s | 0.001658s | 0.001609s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001365s | 0.001378s | 0.001253s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001124s | 0.001130s | 0.001105s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001024s | 0.001031s | 0.001026s | byte equality observed |
| bind_executor.test | 1 | 0.001631s | 0.001633s | 0.001600s | byte equality observed |
| bind_executor_select.test | 1 | 0.001932s | 0.001931s | 0.001935s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001090s | 0.001096s | 0.001067s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001074s | 0.001085s | 0.001037s | byte equality observed |
| buffer.test | 10 | 0.001012s | 0.001014s | 0.001012s | byte equality observed |
| buffer_select.test | 10 | 0.000997s | 0.001011s | 0.001010s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001313s | 0.001293s | 0.001325s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001264s | 0.001276s | 0.001271s | byte equality observed |
| buffered_stream.test | 10 | 0.001282s | 0.001309s | 0.001286s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001274s | 0.001302s | 0.001330s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001313s | 0.001317s | 0.001311s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001284s | 0.001284s | 0.001271s | byte equality observed |
| buffers_iterator.test | 10 | 0.000982s | 0.000995s | 0.001005s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000968s | 0.000986s | 0.000980s | byte equality observed |
| cancel_after.test | 1 | 0.003387s | 0.003287s | 0.003339s | byte equality observed |
| cancel_after_select.test | 1 | 0.002774s | 0.002744s | 0.002750s | byte equality observed |
| cancel_at.test | 1 | 0.003536s | 0.003540s | 0.003399s | byte equality observed |
| cancel_at_select.test | 1 | 0.003427s | 0.003389s | 0.003345s | byte equality observed |
| co_composed.test | 10 | 0.000995s | 0.001010s | 0.001015s | byte equality observed |
| co_composed_select.test | 10 | 0.000974s | 0.000994s | 0.000990s | byte equality observed |
| compose.test | 1 | 0.001704s | 0.001654s | 0.001701s | byte equality observed |
| compose_select.test | 1 | 0.001358s | 0.001372s | 0.001338s | byte equality observed |
| composed.test | 1 | 0.001970s | 0.001989s | 0.002007s | byte equality observed |
| composed_select.test | 1 | 0.001455s | 0.001416s | 0.001449s | byte equality observed |
| config.test | 10 | 0.001078s | 0.001106s | 0.001081s | byte equality observed |
| config_select.test | 10 | 0.001088s | 0.001068s | 0.001078s | byte equality observed |
| connect_pipe.test | 10 | 0.001089s | 0.001104s | 0.001077s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001093s | 0.001066s | 0.001099s | byte equality observed |
| consign.test | 10 | 0.001066s | 0.001067s | 0.001050s | byte equality observed |
| consign_select.test | 10 | 0.001022s | 0.001029s | 0.001006s | byte equality observed |
| deadline_timer.test | 1 | 0.002278s | 0.002302s | 0.002360s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002077s | 0.002047s | 0.002081s | byte equality observed |
| deferred.test | 10 | 0.000967s | 0.000985s | 0.000982s | byte equality observed |
| deferred_select.test | 10 | 0.000921s | 0.000926s | 0.000929s | byte equality observed |
| disposition.test | 10 | 0.000976s | 0.000974s | 0.000972s | byte equality observed |
| disposition_select.test | 10 | 0.000972s | 0.000974s | 0.000971s | byte equality observed |
| error.test | 10 | 0.000957s | 0.000954s | 0.000943s | byte equality observed |
| error_select.test | 10 | 0.000950s | 0.000963s | 0.000943s | byte equality observed |
| inline_executor.test | 10 | 0.000957s | 0.000961s | 0.000956s | byte equality observed |
| inline_executor_select.test | 10 | 0.000961s | 0.000958s | 0.000956s | byte equality observed |
| inline_or_executor.test | 10 | 0.000983s | 0.000976s | 0.000964s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000977s | 0.000978s | 0.000963s | byte equality observed |
| io_context.test | 1 | 0.001873s | 0.001815s | 0.001901s | byte equality observed |
| io_context_select.test | 1 | 0.002197s | 0.002170s | 0.002230s | byte equality observed |
| io_context_strand.test | 1 | 0.002208s | 0.002222s | 0.002216s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001977s | 0.001945s | 0.001976s | byte equality observed |
| ip_host_name.test | 10 | 0.000996s | 0.000991s | 0.000989s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000949s | 0.000939s | 0.000932s | byte equality observed |
| ip_icmp.test | 10 | 0.000979s | 0.000973s | 0.000954s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000971s | 0.000981s | 0.000966s | byte equality observed |
| ip_multicast.test | 10 | 0.001053s | 0.001050s | 0.001053s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001041s | 0.001027s | 0.001021s | byte equality observed |
| ip_tcp.test | 10 | 0.001450s | 0.001429s | 0.001450s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001383s | 0.001357s | 0.001380s | byte equality observed |
| ip_udp.test | 10 | 0.001085s | 0.001060s | 0.001055s | byte equality observed |
| ip_udp_select.test | 10 | 0.001057s | 0.001039s | 0.001048s | byte equality observed |
| ip_unicast.test | 10 | 0.001034s | 0.001010s | 0.001019s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001018s | 0.000990s | 0.001003s | byte equality observed |
| ip_v6_only.test | 10 | 0.001036s | 0.001025s | 0.001018s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001011s | 0.001039s | 0.000995s | byte equality observed |
| is_read_buffered.test | 10 | 0.000942s | 0.001006s | 0.000940s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000954s | 0.000972s | 0.000935s | byte equality observed |
| is_write_buffered.test | 10 | 0.000964s | 0.000967s | 0.000951s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000972s | 0.001000s | 0.000969s | byte equality observed |
| prepend.test | 10 | 0.001068s | 0.001101s | 0.001065s | byte equality observed |
| prepend_select.test | 10 | 0.001042s | 0.001032s | 0.001043s | byte equality observed |
| read.test | 10 | 0.001434s | 0.001410s | 0.001393s | byte equality observed |
| read_at.test | 10 | 0.001838s | 0.001801s | 0.001676s | byte equality observed |
| read_at_select.test | 10 | 0.001825s | 0.001814s | 0.001643s | byte equality observed |
| read_select.test | 10 | 0.001436s | 0.001401s | 0.001431s | byte equality observed |
| read_until.test | 10 | 0.001202s | 0.001184s | 0.001171s | byte equality observed |
| read_until_select.test | 10 | 0.001199s | 0.001177s | 0.001151s | byte equality observed |
| recycling_allocator.test | 10 | 0.001009s | 0.000978s | 0.001010s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000990s | 0.000977s | 0.001025s | byte equality observed |
| signal_set.test | 10 | 0.001028s | 0.001015s | 0.001027s | byte equality observed |
| signal_set_select.test | 10 | 0.001023s | 0.001027s | 0.001012s | byte equality observed |
| socket_base.test | 10 | 0.001135s | 0.001140s | 0.001127s | byte equality observed |
| socket_base_select.test | 10 | 0.001097s | 0.001089s | 0.001083s | byte equality observed |
| spawn.test | 10 | 0.001215s | 0.001188s | 0.001216s | byte equality observed |
| spawn_select.test | 10 | 0.001212s | 0.001192s | 0.001209s | byte equality observed |
| static_thread_pool.test | 10 | 0.001007s | 0.000990s | 0.000992s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000973s | 0.000965s | 0.000960s | byte equality observed |
| strand.test | 1 | 0.001972s | 0.001880s | 0.001920s | byte equality observed |
| strand_select.test | 1 | 0.001632s | 0.001594s | 0.001572s | byte equality observed |
| streambuf.test | 10 | 0.001015s | 0.001047s | 0.001052s | byte equality observed |
| streambuf_select.test | 10 | 0.001014s | 0.001028s | 0.001035s | byte equality observed |
| thread_pool.test | 10 | 0.002164s | 0.002171s | 0.002183s | byte equality observed |
| thread_pool_select.test | 10 | 0.002138s | 0.002146s | 0.002150s | byte equality observed |
| write.test | 10 | 0.001491s | 0.001488s | 0.001452s | byte equality observed |
| write_at.test | 10 | 0.001586s | 0.001596s | 0.001574s | byte equality observed |
| write_at_select.test | 10 | 0.001545s | 0.001591s | 0.001602s | byte equality observed |
| write_select.test | 10 | 0.001450s | 0.001416s | 0.001459s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
