target aarch64 1
declare function @scalar(%x : obj<2x2> [shape=f16x1]) -> obj<2x2> [result_shape=f16x1]
declare function @homogeneous(%x : obj<8x2> [shape=f16x4]) -> obj<6x2> [result_shape=f16x3]
declare function @long(%x : obj<10x2> [shape=f16x5]) -> obj<10x2> [result_shape=f16x5]
declare function @heterogeneous(%x : obj<8x4> [shape=mixed]) -> obj<8x4> [result_shape=mixed]
