use crate::assembler_h::RM;
use crate::emitter_cpp::Error;
use crate::emitter_h::Emitting;
use crate::internal_error_h::InternalError;
use crate::lowir_model_h::{
    TypeKind, VectorOp, VectorShape, kVectorOpCount, shape_of, vector_commutes,
};
use crate::mir_h::{Inst, Operand, OperandKind, kFusedAccumulates};
use crate::registers_h::{Reg, XMM0, kNoReg};

const kX15: Reg = XMM0 + 15;
struct VectorEncoding {
    prefix: u8,
    opcode: u32,
    digit: u8,
}
const kVectorEncodings: [VectorEncoding; kVectorOpCount as usize] = [
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f58,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f58,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f58,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0f58,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f5c,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f5c,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f5c,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0f5c,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f59,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f59,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f59,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0f59,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f5e,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f5e,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f5e,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0f5e,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f5d,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f5d,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f5d,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0f5d,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f5f,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f5f,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f5f,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0f5f,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f54,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f54,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f55,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f55,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f56,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f56,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f57,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f57,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f51,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0f51,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f53,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f52,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f5a,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0f5a,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f10,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0f10,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f12,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f16,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f14,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f14,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f15,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f15,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0fd0,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fd0,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0f7c,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f7c,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0f7d,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f7d,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0ffc,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0ffd,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0ffe,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fd4,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0ff8,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0ff9,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0ffa,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0ffb,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fec,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fed,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fdc,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fdd,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fe8,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fe9,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fd8,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fd9,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fe0,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fe3,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fd5,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3840,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fe5,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fe4,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf380b,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0ff4,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3828,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0ff5,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3804,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0ff6,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf383c,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fee,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf383d,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fde,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf383e,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf383f,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3838,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fea,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3839,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fda,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf383a,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf383b,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fdb,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fdf,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0feb,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fef,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f74,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f75,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f76,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3829,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f64,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f65,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f66,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3837,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0ff1,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0ff2,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0ff3,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fd1,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fd2,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fd3,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fe1,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fe2,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f63,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f6b,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f67,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf382b,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f60,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f61,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f62,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f6c,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f68,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f69,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f6a,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f6d,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3800,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3808,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3809,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf380a,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3801,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3802,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3803,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3805,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3806,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3807,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f51,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f51,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f53,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f52,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f16,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f12,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0f12,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f3841,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf381c,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf381d,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf381e,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3820,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3821,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3822,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3823,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3824,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3825,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3830,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3831,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3832,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3833,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3834,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3835,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f5b,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0fe6,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f5b,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f5b,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0fe6,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fe6,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f5a,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f5a,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0fc2,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fc2,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0fc2,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0fc2,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0fc6,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fc6,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3a0f,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3a0c,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3a0d,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3a0e,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3a44,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3a40,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3a41,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3a21,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3a08,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3a09,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3a0a,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3a0b,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f70,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf2,
        opcode: 0x0f70,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0xf3,
        opcode: 0x0f70,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f71,
        digit: 7,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f72,
        digit: 7,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f73,
        digit: 7,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f71,
        digit: 3,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f72,
        digit: 3,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f73,
        digit: 3,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f71,
        digit: 5,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f72,
        digit: 5,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f73,
        digit: 8,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f73,
        digit: 4,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3814,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3815,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3810,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0f50,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0f50,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0x0fd7,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3817,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3817,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x66,
        opcode: 0xf3817,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0000,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0000,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0000,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0000,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0000,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0000,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0000,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0000,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0000,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0000,
        digit: 0,
    },
    VectorEncoding {
        prefix: 0x00,
        opcode: 0x0000,
        digit: 0,
    },
];

pub(crate) fn vector_integer_domain(op: VectorOp) -> bool {
    (op >= VectorOp::Paddb && op <= VectorOp::Phsubsw)
        || (op >= VectorOp::Phminposuw && op <= VectorOp::Pmovzxdq)
        || matches!(
            op,
            VectorOp::Palignr
                | VectorOp::Pblendw
                | VectorOp::Pclmulqdq
                | VectorOp::Pblendvb
                | VectorOp::Pmovmskb
                | VectorOp::Ptestz
                | VectorOp::Ptestc
                | VectorOp::Ptestnzc
        )
        || (op >= VectorOp::Pshufd && op <= VectorOp::Psrldq)
}

impl<'q> Emitting<'q> {
    pub(crate) fn vector_move(
        &mut self,
        d: Reg,
        src: &Operand,
        int_domain: bool,
    ) -> Result<(), Error> {
        let integer = int_domain && self.function().o3_layout;
        if src.kind != OperandKind::Reg {
            let location = crate::compat::cpp_try!(self.rm(src));
            let (prefix, opcode) = if integer { (0xf3, 0x6f) } else { (0, 0x10) };
            crate::compat::cpp_try!(self.asm_.sse(prefix, opcode, d, &location, false));
        } else if src.reg != d {
            let (prefix, opcode) = if integer { (0x66, 0x6f) } else { (0, 0x28) };
            crate::compat::cpp_try!(self.asm_.sse(prefix, opcode, d, &RM::r(src.reg), false));
        }
        Ok(())
    }
    pub(crate) fn vector_operands(&mut self, inst: &Inst) -> Result<Reg, Error> {
        let op = VectorOp(inst.sub);
        let int_domain = vector_integer_domain(op);
        let d = inst.ops[0].reg;
        let a = &inst.ops[1];
        let src = inst.ops[2].reg;
        if a.kind == OperandKind::Reg && a.reg == d {
            return Ok(src);
        }
        if src != d {
            crate::compat::cpp_try!(self.vector_move(d, a, int_domain));
            return Ok(src);
        }
        if vector_commutes(op) && a.kind == OperandKind::Reg {
            return Ok(a.reg);
        }
        let (prefix, opcode) = if int_domain && self.function().o3_layout {
            (0x66, 0x6f)
        } else {
            (0, 0x28)
        };
        crate::compat::cpp_try!(self.asm_.sse(prefix, opcode, kX15, &RM::r(src), false));
        crate::compat::cpp_try!(self.vector_move(d, a, int_domain));
        Ok(kX15)
    }
    pub(crate) fn vector_special(&mut self, inst: &Inst) -> Result<(), Error> {
        let d = inst.ops[0].reg;
        let a = if inst.nops > 1 {
            inst.ops[1].reg
        } else {
            kNoReg
        };
        match VectorOp(inst.sub) {
            VectorOp::Pzero => {
                crate::compat::cpp_try!(self.asm_.sse(0, 0x57, d, &RM::r(d), false))
            }
            VectorOp::Fromf32 => {
                if a == d {
                    crate::compat::cpp_try!(self.asm_.sse(0x66, 0xef, kX15, &RM::r(kX15), false,));
                    crate::compat::cpp_try!(self.asm_.sse(0xf3, 0x10, kX15, &RM::r(a), false,));
                    crate::compat::cpp_try!(self.asm_.sse(0, 0x28, d, &RM::r(kX15), false,));
                    return Ok(());
                }
                crate::compat::cpp_try!(self.asm_.sse(0x66, 0xef, d, &RM::r(d), false));
                crate::compat::cpp_try!(self.asm_.sse(0xf3, 0x10, d, &RM::r(a), false));
            }
            VectorOp::Fromf64 => {
                crate::compat::cpp_try!(self.asm_.sse(0xf3, 0x7e, d, &RM::r(a), false))
            }
            VectorOp::Fromi32 => {
                crate::compat::cpp_try!(self.asm_.sse(0x66, 0x6e, d, &RM::r(a), false))
            }
            VectorOp::Fromi64 => {
                crate::compat::cpp_try!(self.asm_.sse(0x66, 0x6e, d, &RM::r(a), true))
            }
            VectorOp::Toi32 => {
                crate::compat::cpp_try!(self.asm_.sse_store(0x66, 0x7e, &RM::r(d), a))
            }
            VectorOp::Toi64 => crate::compat::cpp_try!(self.asm_.op(
                0x66,
                true,
                (0x0f7e, 2),
                (a & 15) as u32,
                &RM::r(d),
                (false, 0),
            )),
            _ => {
                return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"a vector operation with no encoding",
                    InternalError::kNoLocation,
                ))
                .into());
            }
        }
        Ok(())
    }
    /// The destination is read as well: `d = d * b + c`, or with
    /// [`kFusedAccumulates`] `d = b * c + d`.
    fn fused_multiply_add(&mut self, inst: &Inst) -> Result<(), Error> {
        let packed = inst.r#type == TypeKind::V128;
        let opcode = match (inst.aux == kFusedAccumulates, packed) {
            (false, true) => 0xa8,
            (false, false) => 0xa9,
            (true, true) => 0xb8,
            (true, false) => 0xb9,
        };
        let last = if inst.ops[2].kind == OperandKind::FImm {
            self.constant_rm(&inst.ops[2])?
        } else {
            self.rm(&inst.ops[2])?
        };
        let wide = VectorOp(inst.sub) == VectorOp::Fmaddpd;
        self.asm_.vex_0f38(
            opcode,
            wide,
            inst.ops[0].reg & 15,
            inst.ops[1].reg & 15,
            &last,
        )
    }
    pub(crate) fn vector_op(&mut self, inst: &Inst) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let e = &kVectorEncodings[inst.sub as usize];
        let bytes = if e.opcode > 0xffff { 3 } else { 2 };
        let encode = |this: &mut Self, reg: u32, src: Reg| {
            this.asm_.op(
                e.prefix,
                false,
                (e.opcode, bytes),
                reg & 15,
                &RM::r(src),
                (false, 0),
            )
        };
        match shape_of(op) {
            VectorShape::Fused => crate::compat::cpp_try!(self.fused_multiply_add(inst)),
            VectorShape::Binary | VectorShape::Blend => {
                let src = crate::compat::cpp_try!(self.vector_operands(inst));
                crate::compat::cpp_try!(encode(self, inst.ops[0].reg as u32, src));
            }
            VectorShape::BinaryImmediate => {
                let src = crate::compat::cpp_try!(self.vector_operands(inst));
                crate::compat::cpp_try!(encode(self, inst.ops[0].reg as u32, src));
                crate::compat::cpp_try!(self.asm_.byte(inst.aux as u8));
            }
            VectorShape::Unary | VectorShape::Mask => {
                crate::compat::cpp_try!(encode(self, inst.ops[0].reg as u32, inst.ops[1].reg,));
            }
            VectorShape::Test => {
                crate::compat::cpp_try!(encode(self, inst.ops[0].reg as u32, inst.ops[1].reg,));
            }
            VectorShape::UnaryImmediate => {
                if e.digit == 0 {
                    crate::compat::cpp_try!(encode(self, inst.ops[0].reg as u32, inst.ops[1].reg,));
                } else {
                    crate::compat::cpp_try!(self.vector_move(
                        inst.ops[0].reg,
                        &inst.ops[1],
                        vector_integer_domain(op),
                    ));
                    crate::compat::cpp_try!(encode(self, e.digit as u32 - 1, inst.ops[0].reg,));
                }
                crate::compat::cpp_try!(self.asm_.byte(inst.aux as u8));
            }
            VectorShape::Zero | VectorShape::FromScalar | VectorShape::ToScalar => {
                crate::compat::cpp_try!(self.vector_special(inst));
            }
            // The byte newtype can represent unnamed values, as can the C++
            // enum. The original switch does nothing for an unnamed shape.
            _ => {}
        }
        Ok(())
    }
}
