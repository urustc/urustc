// Each line has an instruction and the word it assembles to. The program
// compares the two sections.
.arch armv8.6-a+crypto+sha3+sm4+fp16+fp16fml
.arch_extension faminmax

.macro check word, instruction:vararg
  \instruction
  .pushsection .rodata.words, "a"
  .word \word
  .popsection
.endm

.pushsection .rodata.words, "a"
.balign 4
.globl expected_words
expected_words:
.popsection

.text
.balign 4
.globl assembled_words
assembled_words:
  check 0x5ee0b82a, abs d10, d1
  check 0x0ea0ba5b, abs v27.2s, v18.2s
  check 0x4ea0b82f, abs v15.4s, v1.4s
  check 0x5eff8651, add d17, d18, d31
  check 0x0ea587c9, add v9.2s, v30.2s, v5.2s
  check 0x0e298582, add v2.8b, v12.8b, v9.8b
  check 0x0ebe411e, addhn v30.2s, v8.2d, v30.2d
  check 0x0e2a4316, addhn v22.8b, v24.8h, v10.8h
  check 0x4e2d42a4, addhn2 v4.16b, v21.8h, v13.8h
  check 0x4eb8434a, addhn2 v10.4s, v26.2d, v24.2d
  check 0x5ef1b95d, addp d29, v10.2d
  check 0x4e21bf13, addp v19.16b, v24.16b, v1.16b
  check 0x0e3fbfd6, addp v22.8b, v30.8b, v31.8b
  check 0x4e31bbcc, addv b12, v30.16b
  check 0x0e31b869, addv b9, v3.8b
  check 0x4e285832, aesd v18.16b, v1.16b
  check 0x4e284a90, aese v16.16b, v20.16b
  check 0x4e287881, aesimc v1.16b, v4.16b
  check 0x4e286b92, aesmc v18.16b, v28.16b
  check 0x4e241cc8, and v8.16b, v6.16b, v4.16b
  check 0x0e331fb7, and v23.8b, v29.8b, v19.8b
  check 0xce297915, bcax v21.16b, v8.16b, v9.16b, v30.16b
  check 0x1e634231, bfcvt h17, s17
  check 0x0ea168f6, bfcvtn v22.4h, v7.4s
  check 0x4ea1682d, bfcvtn2 v13.8h, v1.4s
  check 0x2e4ffe3f, bfdot v31.2s, v17.4h, v15.4h
  check 0x6e51fe1b, bfdot v27.4s, v16.8h, v17.8h
  check 0x0f64f3d2, bfdot v18.2s, v30.4h, v4.2h[1]
  check 0x4f5cf8d9, bfdot v25.4s, v6.8h, v28.2h[2]
  check 0x2ec7fdc6, bfmlalb v6.4s, v14.8h, v7.8h
  check 0x0ffaf952, bfmlalb v18.4s, v10.8h, v10.h[7]
  check 0x6edffeeb, bfmlalt v11.4s, v23.8h, v31.8h
  check 0x4fdaf3c6, bfmlalt v6.4s, v30.8h, v10.h[1]
  check 0x6e45ed58, bfmmla v24.4s, v10.8h, v5.8h
  check 0x2f001452, bic v18.2s, #0x2
  check 0x6f05143b, bic v27.4s, #0xa1
  check 0x2f07b4ff, bic v31.4h, #0xe7, lsl #8
  check 0x6f00b61c, bic v28.8h, #0x10, lsl #8
  check 0x4e7f1d2f, bic v15.16b, v9.16b, v31.16b
  check 0x0e6f1fc5, bic v5.8b, v30.8b, v15.8b
  check 0x6ee61ce6, bif v6.16b, v7.16b, v6.16b
  check 0x2efd1c49, bif v9.8b, v2.8b, v29.8b
  check 0x6eae1faa, bit v10.16b, v29.16b, v14.16b
  check 0x2ebc1f46, bit v6.8b, v26.8b, v28.8b
  check 0x6e741e50, bsl v16.16b, v18.16b, v20.16b
  check 0x2e6e1efb, bsl v27.8b, v23.8b, v14.8b
  check 0x4e204abe, cls v30.16b, v21.16b
  check 0x0ea04b8a, cls v10.2s, v28.2s
  check 0x6e204a05, clz v5.16b, v16.16b
  check 0x2ea04bc5, clz v5.2s, v30.2s
  check 0x5ee09a37, cmeq d23, d17, #0
  check 0x7ee78cba, cmeq d26, d5, d7
  check 0x4ee09870, cmeq v16.2d, v3.2d, #0
  check 0x4e6098c3, cmeq v3.8h, v6.8h, #0
  check 0x6ef98fa4, cmeq v4.2d, v29.2d, v25.2d
  check 0x6e638f67, cmeq v7.8h, v27.8h, v3.8h
  check 0x7ee08bb0, cmge d16, d29, #0
  check 0x5ef63d5e, cmge d30, d10, d22
  check 0x2ea08bc3, cmge v3.2s, v30.2s, #0
  check 0x6e608937, cmge v23.8h, v9.8h, #0
  check 0x4efc3db4, cmge v20.2d, v13.2d, v28.2d
  check 0x4ead3f64, cmge v4.4s, v27.4s, v13.4s
  check 0x5ee089d5, cmgt d21, d14, #0
  check 0x5eee34be, cmgt d30, d5, d14
  check 0x0e208bf0, cmgt v16.8b, v31.8b, #0
  check 0x4e6088a2, cmgt v2.8h, v5.8h, #0
  check 0x4ee337f1, cmgt v17.2d, v31.2d, v3.2d
  check 0x4e783693, cmgt v19.8h, v20.8h, v24.8h
  check 0x7ef4377c, cmhi d28, d27, d20
  check 0x6ef4342f, cmhi v15.2d, v1.2d, v20.2d
  check 0x2e2d365c, cmhi v28.8b, v18.8b, v13.8b
  check 0x7ee53e5f, cmhs d31, d18, d5
  check 0x2ebf3ffd, cmhs v29.2s, v31.2s, v31.2s
  check 0x2e653e93, cmhs v19.4h, v20.4h, v5.4h
  check 0x7ee098d9, cmle d25, d6, #0
  check 0x6e209936, cmle v22.16b, v9.16b, #0
  check 0x2ea09a64, cmle v4.2s, v19.2s, #0
  check 0x5ee0a991, cmlt d17, d12, #0
  check 0x4ee0aa1a, cmlt v26.2d, v16.2d, #0
  check 0x0e60ab01, cmlt v1.4h, v24.4h, #0
  check 0x5ee38fa9, cmtst d9, d29, d3
  check 0x4ef68e54, cmtst v20.2d, v18.2d, v22.2d
  check 0x0eac8e54, cmtst v20.2s, v18.2s, v12.2s
  check 0x4e2058f9, cnt v25.16b, v7.16b
  check 0x0e205854, cnt v20.8b, v2.8b
  check 0x0e040c8c, dup v12.2s, w4
  check 0x4e040cbb, dup v27.4s, w5
  check 0x4e1f06f6, dup v22.16b, v23.b[15]
  check 0x4e140769, dup v9.4s, v27.s[2]
  check 0x6e3f1cb1, eor v17.16b, v5.16b, v31.16b
  check 0x2e2f1eec, eor v12.8b, v23.8b, v15.8b
  check 0xce171145, eor3 v5.16b, v10.16b, v23.16b, v4.16b
  check 0x6e0b5b3e, ext v30.16b, v25.16b, v11.16b, #0xb
  check 0x2e0d186a, ext v10.8b, v3.8b, v13.8b, #0x3
  check 0x7ed21433, fabd h19, h1, h18
  check 0x7ea9d4ed, fabd s13, s7, s9
  check 0x2ebfd447, fabd v7.2s, v2.2s, v31.2s
  check 0x2edb14ac, fabd v12.4h, v5.4h, v27.4h
  check 0x1ee0c097, fabs h23, h4
  check 0x1e20c20e, fabs s14, s16
  check 0x4ee0facf, fabs v15.2d, v22.2d
  check 0x0ea0fac4, fabs v4.2s, v22.2s
  check 0x7e7becd9, facge d25, d6, d27
  check 0x7e582e73, facge h19, h19, h24
  check 0x2e532d16, facge v22.4h, v8.4h, v19.4h
  check 0x6e39ec86, facge v6.4s, v4.4s, v25.4s
  check 0x7ee9ee14, facgt d20, d16, d9
  check 0x7ed12cde, facgt h30, h6, h17
  check 0x2edf2e54, facgt v20.4h, v18.4h, v31.4h
  check 0x6ea4eca3, facgt v3.4s, v5.4s, v4.4s
  check 0x1e642a3c, fadd d28, d17, d4
  check 0x1e2d2a57, fadd s23, s18, s13
  check 0x4e7fd42f, fadd v15.2d, v1.2d, v31.2d
  check 0x4e27d556, fadd v22.4s, v10.4s, v7.4s
  check 0x7e70d886, faddp d6, v4.2d
  check 0x7e30d88b, faddp s11, v4.2s
  check 0x2e30d5e7, faddp v7.2s, v15.2s, v16.2s
  check 0x6e5d174a, faddp v10.8h, v26.8h, v29.8h
  check 0x4ee7dc7a, famax v26.2d, v3.2d, v7.2d
  check 0x0eb5df27, famax v7.2s, v25.2s, v21.2s
  check 0x2edf1ecc, famin v12.4h, v22.4h, v31.4h
  check 0x6eacdff2, famin v18.4s, v31.4s, v12.4s
  check 0x2e5fe4e8, fcadd v8.4h, v7.4h, v31.4h, #90
  check 0x6e5cf678, fcadd v24.8h, v19.8h, v28.8h, #270
  check 0x1ef5952c, fccmp h9, h21, #0xc, ls
  check 0x1e378769, fccmp s27, s23, #0x9, hi
  check 0x1e7516b3, fccmpe d21, d21, #0x3, ne
  check 0x1ee8a61c, fccmpe h16, h8, #0xc, ge
  check 0x5ef8d9d4, fcmeq h20, h14, #0.0
  check 0x5ea0d9cc, fcmeq s12, s14, #0.0
  check 0x5e63e686, fcmeq d6, d20, d3
  check 0x5e4827dd, fcmeq h29, h30, h8
  check 0x4ee0d84b, fcmeq v11.2d, v2.2d, #0.0
  check 0x4ea0db6a, fcmeq v10.4s, v27.4s, #0.0
  check 0x0e3fe676, fcmeq v22.2s, v19.2s, v31.2s
  check 0x0e5927d7, fcmeq v23.4h, v30.4h, v25.4h
  check 0x7ef8cb9b, fcmge h27, h28, #0.0
  check 0x7ea0cbed, fcmge s13, s31, #0.0
  check 0x7e64e66b, fcmge d11, d19, d4
  check 0x7e482704, fcmge h4, h24, h8
  check 0x6ee0c96d, fcmge v13.2d, v11.2d, #0.0
  check 0x2ef8c94f, fcmge v15.4h, v10.4h, #0.0
  check 0x2e4425a2, fcmge v2.4h, v13.4h, v4.4h
  check 0x6e4a2517, fcmge v23.8h, v8.8h, v10.8h
  check 0x5ee0c955, fcmgt d21, d10, #0.0
  check 0x5ef8c859, fcmgt h25, h2, #0.0
  check 0x7effe5f5, fcmgt d21, d15, d31
  check 0x7ebde433, fcmgt s19, s1, s29
  check 0x0ef8cb98, fcmgt v24.4h, v28.4h, #0.0
  check 0x4ea0ca34, fcmgt v20.4s, v17.4s, #0.0
  check 0x6eebe6d5, fcmgt v21.2d, v22.2d, v11.2d
  check 0x2ebfe468, fcmgt v8.2s, v3.2s, v31.2s
  check 0x6ed3cdba, fcmla v26.2d, v13.2d, v19.2d, #90
  check 0x6e89d782, fcmla v2.4s, v28.4s, v9.4s, #180
  check 0x2f653050, fcmla v16.4h, v2.4h, v5.h[1], #90
  check 0x6f7572b5, fcmla v21.8h, v21.8h, v21.h[1], #270
  check 0x7ef8db30, fcmle h16, h25, #0.0
  check 0x7ea0d8be, fcmle s30, s5, #0.0
  check 0x2ef8db29, fcmle v9.4h, v25.4h, #0.0
  check 0x6ea0dbc2, fcmle v2.4s, v30.4s, #0.0
  check 0x5ef8e946, fcmlt h6, h10, #0.0
  check 0x5ea0e9fa, fcmlt s26, s15, #0.0
  check 0x4ee0ea0a, fcmlt v10.2d, v16.2d, #0.0
  check 0x0ea0eb05, fcmlt v5.2s, v24.2s, #0.0
  check 0x1e602008, fcmp d0, #0.0
  check 0x1e6d2180, fcmp d12, d13
  check 0x1e2f20e0, fcmp s7, s15
  check 0x1ee320b0, fcmpe h5, h3
  check 0x1e272030, fcmpe s1, s7
  check 0x1e7cced7, fcsel d23, d22, d28, gt
  check 0x1e297d07, fcsel s7, s8, s9, vc
  check 0x1e624315, fcvt s21, d24
  check 0x1ee24113, fcvt s19, h8
  check 0x5e61cacc, fcvtas d12, d22
  check 0x5e79cacd, fcvtas h13, h22
  check 0x1e640291, fcvtas w17, d20
  check 0x1ee401a2, fcvtas w2, h13
  check 0x0e79ca64, fcvtas v4.4h, v19.4h
  check 0x4e21ca4f, fcvtas v15.4s, v18.4s
  check 0x7e61c8cd, fcvtau d13, d6
  check 0x7e21c8e3, fcvtau s3, s7
  check 0x1e2502d1, fcvtau w17, s22
  check 0x9e65010e, fcvtau x14, d8
  check 0x2e21cac4, fcvtau v4.2s, v22.2s
  check 0x6e21cbd6, fcvtau v22.4s, v30.4s
  check 0x0e6179aa, fcvtl v10.2d, v13.2s
  check 0x0e217824, fcvtl v4.4s, v1.4h
  check 0x4e617894, fcvtl2 v20.2d, v4.4s
  check 0x4e217afe, fcvtl2 v30.4s, v23.8h
  check 0x5e79bb9d, fcvtms h29, h28
  check 0x5e21b96b, fcvtms s11, s11
  check 0x1e300345, fcvtms w5, s26
  check 0x9e700189, fcvtms x9, d12
  check 0x0e21bb8b, fcvtms v11.2s, v28.2s
  check 0x4e21b8a7, fcvtms v7.4s, v5.4s
  check 0x7e61b9ec, fcvtmu d12, d15
  check 0x7e79ba69, fcvtmu h9, h19
  check 0x1ef101dc, fcvtmu w28, h14
  check 0x9ef10192, fcvtmu x18, h12
  check 0x2e79b95e, fcvtmu v30.4h, v10.4h
  check 0x6e21bafe, fcvtmu v30.4s, v23.4s
  check 0x0e61686b, fcvtn v11.2s, v3.2d
  check 0x0e2168eb, fcvtn v11.4h, v7.4s
  check 0x4e6168d6, fcvtn2 v22.4s, v6.2d
  check 0x4e21684b, fcvtn2 v11.8h, v2.4s
  check 0x5e79a8db, fcvtns h27, h6
  check 0x5e21a8a2, fcvtns s2, s5
  check 0x1e600058, fcvtns w24, d2
  check 0x1e20003a, fcvtns w26, s1
  check 0x4e61ab6f, fcvtns v15.2d, v27.2d
  check 0x4e79a8bd, fcvtns v29.8h, v5.8h
  check 0x7e79ab71, fcvtnu h17, h27
  check 0x7e21ab8b, fcvtnu s11, s28
  check 0x1e210086, fcvtnu w6, s4
  check 0x9ee103a5, fcvtnu x5, h29
  check 0x2e79aad7, fcvtnu v23.4h, v22.4h
  check 0x6e21ab84, fcvtnu v4.4s, v28.4s
  check 0x5ef9aa2a, fcvtps h10, h17
  check 0x5ea1a977, fcvtps s23, s11
  check 0x1ee80218, fcvtps w24, h16
  check 0x1e28012f, fcvtps w15, s9
  check 0x4ee1ab23, fcvtps v3.2d, v25.2d
  check 0x4ef9ab09, fcvtps v9.8h, v24.8h
  check 0x7ef9a96f, fcvtpu h15, h11
  check 0x7ea1a926, fcvtpu s6, s9
  check 0x1e2900fe, fcvtpu w30, s7
  check 0x9e290175, fcvtpu x21, s11
  check 0x2ef9a8ec, fcvtpu v12.4h, v7.4h
  check 0x6ea1a9f4, fcvtpu v20.4s, v15.4s
  check 0x7e616a38, fcvtxn s24, d17
  check 0x2e616bb9, fcvtxn v25.2s, v29.2d
  check 0x6e616ac2, fcvtxn2 v2.4s, v22.2d
  check 0x5ef9ba12, fcvtzs h18, h16
  check 0x5ea1bbcd, fcvtzs s13, s30
  check 0x5f16fed8, fcvtzs h24, h22, #0xa
  check 0x5f33ff1a, fcvtzs s26, s24, #0xd
  check 0x1e3801ab, fcvtzs w11, s13
  check 0x9e380362, fcvtzs x2, s27
  check 0x9e582a64, fcvtzs x4, d19, #0x36
  check 0x9e18730f, fcvtzs x15, s24, #0x24
  check 0x0ea1b92b, fcvtzs v11.2s, v9.2s
  check 0x0ef9b895, fcvtzs v21.4h, v4.4h
  check 0x0f15fc9d, fcvtzs v29.4h, v4.4h, #0xb
  check 0x4f3cfe64, fcvtzs v4.4s, v19.4s, #0x4
  check 0x7ee1bbd2, fcvtzu d18, d30
  check 0x7ef9b971, fcvtzu h17, h11
  check 0x7f40fd4c, fcvtzu d12, d10, #0x40
  check 0x7f30ffd8, fcvtzu s24, s30, #0x10
  check 0x1ef9024c, fcvtzu w12, h18
  check 0x1e390111, fcvtzu w17, s8
  check 0x1e198327, fcvtzu w7, s25, #0x20
  check 0x9e594efd, fcvtzu x29, d23, #0x2d
  check 0x6ee1bb70, fcvtzu v16.2d, v27.2d
  check 0x6ea1ba59, fcvtzu v25.4s, v18.4s
  check 0x2f37ffbb, fcvtzu v27.2s, v29.2s, #0x9
  check 0x6f37fd90, fcvtzu v16.4s, v12.4s, #0x9
  check 0x1eee1a3f, fdiv h31, h17, h14
  check 0x1e3c1a14, fdiv s20, s16, s28
  check 0x6e66fed1, fdiv v17.2d, v22.2d, v6.2d
  check 0x2e26fd6e, fdiv v14.2s, v11.2s, v6.2s
  check 0x1e7e0218, fjcvtzs w24, d16
  check 0x1f5f6b08, fmadd d8, d24, d31, d26
  check 0x1fda7082, fmadd h2, h4, h26, h28
  check 0x1e6249f4, fmax d20, d15, d2
  check 0x1e3948d0, fmax s16, s6, s25
  check 0x0e22f51f, fmax v31.2s, v8.2s, v2.2s
  check 0x4e563670, fmax v16.8h, v19.8h, v22.8h
  check 0x1e7f6a71, fmaxnm d17, d19, d31
  check 0x1e2d6870, fmaxnm s16, s3, s13
  check 0x0e3fc555, fmaxnm v21.2s, v10.2s, v31.2s
  check 0x4e3fc59e, fmaxnm v30.4s, v12.4s, v31.4s
  check 0x7e70c950, fmaxnmp d16, v10.2d
  check 0x7e30c8e3, fmaxnmp s3, v7.2s
  check 0x6e7fc7d6, fmaxnmp v22.2d, v30.2d, v31.2d
  check 0x2e2bc6ec, fmaxnmp v12.2s, v23.2s, v11.2s
  check 0x0e30cbb5, fmaxnmv h21, v29.4h
  check 0x4e30c8f7, fmaxnmv h23, v7.8h
  check 0x7e70f9e3, fmaxp d3, v15.2d
  check 0x5e30fb72, fmaxp h18, v27.2h
  check 0x6e62f51a, fmaxp v26.2d, v8.2d, v2.2d
  check 0x6e5235bd, fmaxp v29.8h, v13.8h, v18.8h
  check 0x4e30f92b, fmaxv h11, v9.8h
  check 0x6e30f9e8, fmaxv s8, v15.4s
  check 0x1ee55be7, fmin h7, h31, h5
  check 0x1e305822, fmin s2, s1, s16
  check 0x4ef4f53c, fmin v28.2d, v9.2d, v20.2d
  check 0x4edd364d, fmin v13.8h, v18.8h, v29.8h
  check 0x1e797bab, fminnm d11, d29, d25
  check 0x1e3a78ac, fminnm s12, s5, s26
  check 0x0ebfc66c, fminnm v12.2s, v19.2s, v31.2s
  check 0x0ecd04d9, fminnm v25.4h, v6.4h, v13.4h
  check 0x7ef0c938, fminnmp d24, v9.2d
  check 0x5eb0c9cb, fminnmp h11, v14.2h
  check 0x2edb0603, fminnmp v3.4h, v16.4h, v27.4h
  check 0x6eacc7d1, fminnmp v17.4s, v30.4s, v12.4s
  check 0x0eb0c9f4, fminnmv h20, v15.4h
  check 0x4eb0c8a6, fminnmv h6, v5.8h
  check 0x5eb0f827, fminp h7, v1.2h
  check 0x7eb0f9a2, fminp s2, v13.2s
  check 0x6ef0f73c, fminp v28.2d, v25.2d, v16.2d
  check 0x2ede3669, fminp v9.4h, v19.4h, v30.4h
  check 0x0eb0fb07, fminv h7, v24.4h
  check 0x4eb0f992, fminv h18, v12.8h
  check 0x5f1812f0, fmla h16, h23, v8.h[1]
  check 0x5f9518de, fmla s30, s6, v21.s[2]
  check 0x0e540f4a, fmla v10.4h, v26.4h, v20.4h
  check 0x4e5f0e86, fmla v6.8h, v20.8h, v31.8h
  check 0x0fb71bb0, fmla v16.2s, v29.2s, v23.s[3]
  check 0x0f1f1972, fmla v18.4h, v11.4h, v15.h[5]
  check 0x0e31ecf2, fmlal v18.2s, v7.2h, v17.2h
  check 0x4e27ed29, fmlal v9.4s, v9.4h, v7.4h
  check 0x0f8a0bf5, fmlal v21.2s, v31.2h, v10.h[4]
  check 0x4f9409cd, fmlal v13.4s, v14.4h, v4.h[5]
  check 0x2e26cf50, fmlal2 v16.2s, v26.2h, v6.2h
  check 0x6e3fcd92, fmlal2 v18.4s, v12.4h, v31.4h
  check 0x2fa28092, fmlal2 v18.2s, v4.2h, v2.h[2]
  check 0x6fba895c, fmlal2 v28.4s, v10.4h, v10.h[7]
  check 0x5fc65abe, fmls d30, d21, v6.d[1]
  check 0x5fb759dd, fmls s29, s14, v23.s[3]
  check 0x4eefcd5a, fmls v26.2d, v10.2d, v15.2d
  check 0x4ed80c53, fmls v19.8h, v2.8h, v24.8h
  check 0x4fdf5b8e, fmls v14.2d, v28.2d, v31.d[1]
  check 0x0f165843, fmls v3.4h, v2.4h, v6.h[5]
  check 0x0ebfedea, fmlsl v10.2s, v15.2h, v31.2h
  check 0x4eb2efaf, fmlsl v15.4s, v29.4h, v18.4h
  check 0x0fbf4247, fmlsl v7.2s, v18.2h, v15.h[3]
  check 0x4fa9402a, fmlsl v10.4s, v1.4h, v9.h[2]
  check 0x2ea8cede, fmlsl2 v30.2s, v22.2h, v8.2h
  check 0x6ebaccfb, fmlsl2 v27.4s, v7.4h, v26.4h
  check 0x2f91cb4c, fmlsl2 v12.2s, v26.2h, v1.h[5]
  check 0x6fb9c35f, fmlsl2 v31.4s, v26.4h, v9.h[3]
  check 0x1e7e901b, fmov d27, #-1.25000000
  check 0x1ef01004, fmov h4, #-2.00000000
  check 0x1ee0430c, fmov h12, h24
  check 0x1e20432e, fmov s14, s25
  check 0x1ee702b5, fmov h21, w21
  check 0x1e270324, fmov s4, w25
  check 0x1e2601fb, fmov w27, s15
  check 0x9e6602b9, fmov x25, d21
  check 0x9eae0371, fmov x17, v27.d[1]
  check 0x0f06fef4, fmov v20.4h, #-0.35937500
  check 0x4f01fe30, fmov v16.8h, #17.00000000
  check 0x9eaf0372, fmov v18.d[1], x27
  check 0x1fc2b1fb, fmsub h27, h15, h2, h12
  check 0x1f16cc64, fmsub s4, s3, s22, s19
  check 0x1efe0a7d, fmul h29, h19, h30
  check 0x1e3e09ec, fmul s12, s15, s30
  check 0x5fc39a67, fmul d7, d19, v3.d[1]
  check 0x5f0d9821, fmul h1, h1, v13.h[4]
  check 0x2e481eb6, fmul v22.4h, v21.4h, v8.4h
  check 0x6e441e2b, fmul v11.8h, v17.8h, v4.8h
  check 0x0f3698bc, fmul v28.4h, v5.4h, v6.h[7]
  check 0x4fbf938e, fmul v14.4s, v28.4s, v31.s[1]
  check 0x5e6fdda1, fmulx d1, d13, d15
  check 0x5e5b1d2e, fmulx h14, h9, h27
  check 0x7fc8997b, fmulx d27, d11, v8.d[1]
  check 0x7fbf99f0, fmulx s16, s15, v31.s[3]
  check 0x4e22dee9, fmulx v9.4s, v23.4s, v2.4s
  check 0x4e5c1c3e, fmulx v30.8h, v1.8h, v28.8h
  check 0x2f979be6, fmulx v6.2s, v31.2s, v23.s[2]
  check 0x2f1a9026, fmulx v6.4h, v1.4h, v10.h[1]
  check 0x1e6140d9, fneg d25, d6
  check 0x1e214226, fneg s6, s17
  check 0x6ee0f9bf, fneg v31.2d, v13.2d
  check 0x6ea0f929, fneg v9.4s, v9.4s
  check 0x1fe23514, fnmadd h20, h8, h2, h13
  check 0x1f3a3ac7, fnmadd s7, s22, s26, s14
  check 0x1f77d4ae, fnmsub d14, d5, d23, d21
  check 0x1fffcf98, fnmsub h24, h28, h31, h19
  check 0x1e6b8961, fnmul d1, d11, d11
  check 0x1e308850, fnmul s16, s2, s16
  check 0x5ef9db75, frecpe h21, h27
  check 0x5ea1d8b0, frecpe s16, s5
  check 0x0ea1db09, frecpe v9.2s, v24.2s
  check 0x0ef9da0a, frecpe v10.4h, v16.4h
  check 0x5e5f3ce6, frecps h6, h7, h31
  check 0x5e3ffc46, frecps s6, s2, s31
  check 0x4e22fe44, frecps v4.4s, v18.4s, v2.4s
  check 0x4e4e3f48, frecps v8.8h, v26.8h, v14.8h
  check 0x5ee1f8f7, frecpx d23, d7
  check 0x5ea1f897, frecpx s23, s4
  check 0x1e68c25d, frint32x d29, d18
  check 0x1e28c3d8, frint32x s24, s30
  check 0x2e21ea0b, frint32x v11.2s, v16.2s
  check 0x6e21e967, frint32x v7.4s, v11.4s
  check 0x1e6841b4, frint32z d20, d13
  check 0x1e28437b, frint32z s27, s27
  check 0x4e61ea3c, frint32z v28.2d, v17.2d
  check 0x4e21e825, frint32z v5.4s, v1.4s
  check 0x1e69c245, frint64x d5, d18
  check 0x1e29c14a, frint64x s10, s10
  check 0x6e61f90d, frint64x v13.2d, v8.2d
  check 0x2e21fa01, frint64x v1.2s, v16.2s
  check 0x1e6941b9, frint64z d25, d13
  check 0x1e2943b7, frint64z s23, s29
  check 0x0e21f849, frint64z v9.2s, v2.2s
  check 0x4e21f949, frint64z v9.4s, v10.4s
  check 0x1e66430f, frinta d15, d24
  check 0x1e26427a, frinta s26, s19
  check 0x2e218bcd, frinta v13.2s, v30.2s
  check 0x6e798886, frinta v6.8h, v4.8h
  check 0x1e67c1a7, frinti d7, d13
  check 0x1ee7c31e, frinti h30, h24
  check 0x6ea198c4, frinti v4.4s, v6.4s
  check 0x6ef99a53, frinti v19.8h, v18.8h
  check 0x1ee54389, frintm h9, h28
  check 0x1e254344, frintm s4, s26
  check 0x0e2199ef, frintm v15.2s, v15.2s
  check 0x4e219b75, frintm v21.4s, v27.4s
  check 0x1ee44369, frintn h9, h27
  check 0x1e2441d9, frintn s25, s14
  check 0x4e618908, frintn v8.2d, v8.2d
  check 0x0e798aed, frintn v13.4h, v23.4h
  check 0x1e64c175, frintp d21, d11
  check 0x1ee4c156, frintp h22, h10
  check 0x0ef98bd1, frintp v17.4h, v30.4h
  check 0x4ef98b7c, frintp v28.8h, v27.8h
  check 0x1ee74385, frintx h5, h28
  check 0x1e2740a8, frintx s8, s5
  check 0x2e219b3b, frintx v27.2s, v25.2s
  check 0x2e7999e9, frintx v9.4h, v15.4h
  check 0x1e65c09b, frintz d27, d4
  check 0x1ee5c28b, frintz h11, h20
  check 0x4ea19bae, frintz v14.4s, v29.4s
  check 0x4ef9991f, frintz v31.8h, v8.8h
  check 0x7ee1d834, frsqrte d20, d1
  check 0x7ef9da9f, frsqrte h31, h20
  check 0x6ee1d852, frsqrte v18.2d, v2.2d
  check 0x6ea1dad1, frsqrte v17.4s, v22.4s
  check 0x5efdfd24, frsqrts d4, d9, d29
  check 0x5ea4fe92, frsqrts s18, s20, s4
  check 0x4effffd6, frsqrts v22.2d, v30.2d, v31.2d
  check 0x0ede3dfc, frsqrts v28.4h, v15.4h, v30.4h
  check 0x1e61c070, fsqrt d16, d3
  check 0x1e21c291, fsqrt s17, s20
  check 0x2ef9fa6f, fsqrt v15.4h, v19.4h
  check 0x6ea1f98d, fsqrt v13.4s, v12.4s
  check 0x1e6b3851, fsub d17, d2, d11
  check 0x1ef43ad8, fsub h24, h22, h20
  check 0x4efdd7fb, fsub v27.2d, v31.2d, v29.2d
  check 0x4eb5d763, fsub v3.4s, v27.4s, v21.4s
  check 0x0d401c87, ld1 { v7.b }[7], [x4]
  check 0x0d4093fc, ld1 { v28.s }[1], [sp]
  check 0x0ddf0a03, ld1 { v3.b }[2], [x16], #1
  check 0x0ddf9143, ld1 { v3.s }[1], [x10], #4
  check 0x0dc21dc6, ld1 { v6.b }[7], [x14], x2
  check 0x0ddd4876, ld1 { v22.h }[1], [x3], x29
  check 0x4c407fe9, ld1 { v9.2d }, [sp]
  check 0x0c4078ec, ld1 { v12.2s }, [x7]
  check 0x0cdf77fd, ld1 { v29.4h }, [sp], #8
  check 0x0cdf7211, ld1 { v17.8b }, [x16], #8
  check 0x0cc77fe5, ld1 { v5.1d }, [sp], x7
  check 0x4ccd7fe3, ld1 { v3.2d }, [sp], x13
  check 0x0c40afeb, ld1 { v11.1d, v12.1d }, [sp]
  check 0x4c40abf5, ld1 { v21.4s, v22.4s }, [sp]
  check 0x0cdfae3d, ld1 { v29.1d, v30.1d }, [x17], #16
  check 0x0cdfa7fc, ld1 { v28.4h, v29.4h }, [sp], #16
  check 0x0cddaffa, ld1 { v26.1d, v27.1d }, [sp], x29
  check 0x0ccaa57c, ld1 { v28.4h, v29.4h }, [x11], x10
  check 0x4c40605a, ld1 { v26.16b, v27.16b, v28.16b }, [x2]
  check 0x4c406ff0, ld1 { v16.2d, v17.2d, v18.2d }, [sp]
  check 0x4cdf6251, ld1 { v17.16b, v18.16b, v19.16b }, [x18], #48
  check 0x0cdf67e4, ld1 { v4.4h, v5.4h, v6.4h }, [sp], #24
  check 0x4cc86b79, ld1 { v25.4s, v26.4s, v27.4s }, [x27], x8
  check 0x0cd863fa, ld1 { v26.8b, v27.8b, v28.8b }, [sp], x24
  check 0x0c402fec, ld1 { v12.1d, v13.1d, v14.1d, v15.1d }, [sp]
  check 0x4c402fe6, ld1 { v6.2d, v7.2d, v8.2d, v9.2d }, [sp]
  check 0x4cdf23f9, ld1 { v25.16b, v26.16b, v27.16b, v28.16b }, [sp], #64
  check 0x4cdf2be9, ld1 { v9.4s, v10.4s, v11.4s, v12.4s }, [sp], #64
  check 0x0cc82f29, ld1 { v9.1d, v10.1d, v11.1d, v12.1d }, [x25], x8
  check 0x4cd12ad8, ld1 { v24.4s, v25.4s, v26.4s, v27.4s }, [x22], x17
  check 0x0d40c3e1, ld1r { v1.8b }, [sp]
  check 0x4d40c7fb, ld1r { v27.8h }, [sp]
  check 0x0ddfcf82, ld1r { v2.1d }, [x28], #8
  check 0x4ddfcbc6, ld1r { v6.4s }, [x30], #4
  check 0x4dddc3fb, ld1r { v27.16b }, [sp], x29
  check 0x0dd6cbfa, ld1r { v26.2s }, [sp], x22
  check 0x4d601c69, ld2 { v9.b, v10.b }[15], [x3]
  check 0x4d6087fd, ld2 { v29.d, v30.d }[1], [sp]
  check 0x4dff86d1, ld2 { v17.d, v18.d }[1], [x22], #16
  check 0x0dff91ad, ld2 { v13.s, v14.s }[1], [x13], #8
  check 0x4df35095, ld2 { v21.h, v22.h }[6], [x4], x19
  check 0x4df382c7, ld2 { v7.s, v8.s }[2], [x22], x19
  check 0x4c4083eb, ld2 { v11.16b, v12.16b }, [sp]
  check 0x0c4087fa, ld2 { v26.4h, v27.4h }, [sp]
  check 0x4cdf8c78, ld2 { v24.2d, v25.2d }, [x3], #32
  check 0x0cdf87fc, ld2 { v28.4h, v29.4h }, [sp], #16
  check 0x4cd88fea, ld2 { v10.2d, v11.2d }, [sp], x24
  check 0x4cc1892e, ld2 { v14.4s, v15.4s }, [x9], x1
  check 0x4d60cbf7, ld2r { v23.4s, v24.4s }, [sp]
  check 0x4d60c433, ld2r { v19.8h, v20.8h }, [x1]
  check 0x0dffcbb8, ld2r { v24.2s, v25.2s }, [x29], #8
  check 0x4dffc91e, ld2r { v30.4s, v31.4s }, [x8], #8
  check 0x4de7cfe8, ld2r { v8.2d, v9.2d }, [sp], x7
  check 0x0df1c85c, ld2r { v28.2s, v29.2s }, [x2], x17
  check 0x4d403ead, ld3 { v13.b, v14.b, v15.b }[15], [x21]
  check 0x4d4073f5, ld3 { v21.h, v22.h, v23.h }[6], [sp]
  check 0x4ddfa7f6, ld3 { v22.d, v23.d, v24.d }[1], [sp], #24
  check 0x4ddfa605, ld3 { v5.d, v6.d, v7.d }[1], [x16], #24
  check 0x4dc263e8, ld3 { v8.h, v9.h, v10.h }[4], [sp], x2
  check 0x4dd1a3ce, ld3 { v14.s, v15.s, v16.s }[2], [x30], x17
  check 0x4c404fef, ld3 { v15.2d, v16.2d, v17.2d }, [sp]
  check 0x4c404f02, ld3 { v2.2d, v3.2d, v4.2d }, [x24]
  check 0x0cdf4645, ld3 { v5.4h, v6.4h, v7.4h }, [x18], #24
  check 0x4cdf49ca, ld3 { v10.4s, v11.4s, v12.4s }, [x14], #48
  check 0x0ccf47f2, ld3 { v18.4h, v19.4h, v20.4h }, [sp], x15
  check 0x0cd740ac, ld3 { v12.8b, v13.8b, v14.8b }, [x5], x23
  check 0x0d40ecd5, ld3r { v21.1d, v22.1d, v23.1d }, [x6]
  check 0x4d40e7c8, ld3r { v8.8h, v9.8h, v10.8h }, [x30]
  check 0x4ddfe3f9, ld3r { v25.16b, v26.16b, v27.16b }, [sp], #3
  check 0x4ddfe7f4, ld3r { v20.8h, v21.8h, v22.8h }, [sp], #6
  check 0x4dc2e243, ld3r { v3.16b, v4.16b, v5.16b }, [x18], x2
  check 0x4dc6ebf5, ld3r { v21.4s, v22.4s, v23.4s }, [sp], x6
  check 0x0d6027f9, ld4 { v25.b, v26.b, v27.b, v28.b }[1], [sp]
  check 0x4d60b141, ld4 { v1.s, v2.s, v3.s, v4.s }[3], [x10]
  check 0x4dff2856, ld4 { v22.b, v23.b, v24.b, v25.b }[10], [x2], #4
  check 0x4dff7be7, ld4 { v7.h, v8.h, v9.h, v10.h }[7], [sp], #8
  check 0x0df8288b, ld4 { v11.b, v12.b, v13.b, v14.b }[2], [x4], x24
  check 0x4de5a097, ld4 { v23.s, v24.s, v25.s, v26.s }[2], [x4], x5
  check 0x4c400bf6, ld4 { v22.4s, v23.4s, v24.4s, v25.4s }, [sp]
  check 0x4c400b36, ld4 { v22.4s, v23.4s, v24.4s, v25.4s }, [x25]
  check 0x0cdf09c2, ld4 { v2.2s, v3.2s, v4.2s, v5.2s }, [x14], #32
  check 0x4cdf0bf6, ld4 { v22.4s, v23.4s, v24.4s, v25.4s }, [sp], #64
  check 0x4cc503b2, ld4 { v18.16b, v19.16b, v20.16b, v21.16b }, [x29], x5
  check 0x4cce07f7, ld4 { v23.8h, v24.8h, v25.8h, v26.8h }, [sp], x14
  check 0x4d60e28e, ld4r { v14.16b, v15.16b, v16.16b, v17.16b }, [x20]
  check 0x4d60e9e4, ld4r { v4.4s, v5.4s, v6.4s, v7.4s }, [x15]
  check 0x0dffe4b4, ld4r { v20.4h, v21.4h, v22.4h, v23.4h }, [x5], #8
  check 0x0dffe3f2, ld4r { v18.8b, v19.8b, v20.8b, v21.8b }, [sp], #4
  check 0x4df2e3f7, ld4r { v23.16b, v24.16b, v25.16b, v26.16b }, [sp], x18
  check 0x0df8e3f2, ld4r { v18.8b, v19.8b, v20.8b, v21.8b }, [sp], x24
  check 0x0eaa94d1, mla v17.2s, v6.2s, v10.2s
  check 0x4ea89582, mla v2.4s, v12.4s, v8.4s
  check 0x2f6d0ad2, mla v18.4h, v22.4h, v13.h[6]
  check 0x6fa302ef, mla v15.4s, v23.4s, v3.s[1]
  check 0x6e3a961c, mls v28.16b, v16.16b, v26.16b
  check 0x6e6b976c, mls v12.8h, v27.8h, v11.8h
  check 0x2fb34910, mls v16.2s, v8.2s, v19.s[3]
  check 0x6f6b43c6, mls v6.8h, v30.8h, v11.h[2]
  check 0x5e1804fa, mov d26, v7.d[1]
  check 0x5e060693, mov h19, v20.h[1]
  check 0x0e143f7c, mov w28, v27.s[2]
  check 0x4e183e0f, mov x15, v16.d[1]
  check 0x4ebe1fd3, mov v19.16b, v30.16b
  check 0x0eae1dd4, mov v20.8b, v14.8b
  check 0x4e161cc5, mov v5.h[5], w6
  check 0x4e1c1d84, mov v4.s[3], w12
  check 0x6e184766, mov v6.d[1], v27.d[1]
  check 0x6e1a74ca, mov v10.h[6], v6.h[7]
  check 0x2f02e4fa, movi d26, #0xff000000ffffff
  check 0x6f06e535, movi v21.2d, #0xffff0000ff0000ff
  check 0x0f038647, movi v7.4h, #0x72
  check 0x4f054482, movi v2.4s, #0xa4, lsl #16
  check 0x4f02a6c1, movi v1.8h, #0x56, lsl #8
  check 0x0f06d4a9, movi v9.2s, #0xc5, msl #16
  check 0x4f00d431, movi v17.4s, #0x1, msl #16
  check 0x0e629c9a, mul v26.4h, v4.4h, v2.4h
  check 0x0e299e29, mul v9.8b, v17.8b, v9.8b
  check 0x0f9f8bd5, mul v21.2s, v30.2s, v31.s[2]
  check 0x4fbe89ba, mul v26.4s, v13.4s, v30.s[3]
  check 0x6e205849, mvn v9.16b, v2.16b
  check 0x2e2058b8, mvn v24.8b, v5.8b
  check 0x2f060659, mvni v25.2s, #0xd2
  check 0x6f00862c, mvni v12.8h, #0x11
  check 0x2f06240f, mvni v15.2s, #0xc0, lsl #8
  check 0x6f00a6dd, mvni v29.8h, #0x16, lsl #8
  check 0x2f05c586, mvni v6.2s, #0xac, msl #8
  check 0x6f00c568, mvni v8.4s, #0xb, msl #8
  check 0x7ee0bafb, neg d27, d23
  check 0x6ee0bafe, neg v30.2d, v23.2d
  check 0x6e60b866, neg v6.8h, v3.8h
  check 0x4ef51fb9, orn v25.16b, v29.16b, v21.16b
  check 0x0eff1c69, orn v9.8b, v3.8b, v31.8b
  check 0x4f051701, orr v1.4s, #0xb8
  check 0x4f00945b, orr v27.8h, #0x2
  check 0x0f0076a4, orr v4.2s, #0x15, lsl #24
  check 0x4f00568a, orr v10.4s, #0x14, lsl #16
  check 0x4ebe1e46, orr v6.16b, v18.16b, v30.16b
  check 0x0eab1fcb, orr v11.8b, v30.8b, v11.8b
  check 0x6e2a9f38, pmul v24.16b, v25.16b, v10.16b
  check 0x2e3d9fba, pmul v26.8b, v29.8b, v29.8b
  check 0x0eeae022, pmull v2.1q, v1.1d, v10.1d
  check 0x0e25e1c8, pmull v8.8h, v14.8b, v5.8b
  check 0x4ef9e3f5, pmull2 v21.1q, v31.2d, v25.2d
  check 0x4e31e1e3, pmull2 v3.8h, v15.16b, v17.16b
  check 0x2ebf43c5, raddhn v5.2s, v30.2d, v31.2d
  check 0x2e3b40b1, raddhn v17.8b, v5.8h, v27.8h
  check 0x6e25438b, raddhn2 v11.16b, v28.8h, v5.8h
  check 0x6e7f43af, raddhn2 v15.8h, v29.4s, v31.4s
  check 0xce6f8e09, rax1 v9.2d, v16.2d, v15.2d
  check 0x6e605a0e, rbit v14.16b, v16.16b
  check 0x2e6058ea, rbit v10.8b, v7.8b
  check 0x4e20197c, rev16 v28.16b, v11.16b
  check 0x0e201b93, rev16 v19.8b, v28.8b
  check 0x2e60084d, rev32 v13.4h, v2.4h
  check 0x2e200bce, rev32 v14.8b, v30.8b
  check 0x4e200b70, rev64 v16.16b, v27.16b
  check 0x0e6009fd, rev64 v29.4h, v15.4h
  check 0x0f278c6e, rshrn v14.2s, v3.2d, #0x19
  check 0x0f1f8fb8, rshrn v24.4h, v29.4s, #0x1
  check 0x4f0e8d10, rshrn2 v16.16b, v8.8h, #0x2
  check 0x4f238d96, rshrn2 v22.4s, v12.2d, #0x1d
  check 0x2eb06296, rsubhn v22.2s, v20.2d, v16.2d
  check 0x2e6f63b0, rsubhn v16.4h, v29.4s, v15.4s
  check 0x6e3d624f, rsubhn2 v15.16b, v18.8h, v29.8h
  check 0x6ebf624c, rsubhn2 v12.4s, v18.2d, v31.2d
  check 0x0e707ec1, saba v1.4h, v22.4h, v16.4h
  check 0x4e687c2e, saba v14.8h, v1.8h, v8.8h
  check 0x0ebf52f6, sabal v22.2d, v23.2s, v31.2s
  check 0x0e2f51da, sabal v26.8h, v14.8b, v15.8b
  check 0x4e7a5113, sabal2 v19.4s, v8.8h, v26.8h
  check 0x4e3052ee, sabal2 v14.8h, v23.16b, v16.16b
  check 0x0ebe77df, sabd v31.2s, v30.2s, v30.2s
  check 0x4eb67768, sabd v8.4s, v27.4s, v22.4s
  check 0x0ebc73f1, sabdl v17.2d, v31.2s, v28.2s
  check 0x0e6172c6, sabdl v6.4s, v22.4h, v1.4h
  check 0x4e7773bb, sabdl2 v27.4s, v29.8h, v23.8h
  check 0x4e3f7350, sabdl2 v16.8h, v26.16b, v31.16b
  check 0x4ea06b1f, sadalp v31.2d, v24.4s
  check 0x4e206b1d, sadalp v29.8h, v24.16b
  check 0x0eb802e8, saddl v8.2d, v23.2s, v24.2s
  check 0x0e3802ed, saddl v13.8h, v23.8b, v24.8b
  check 0x4ebd023c, saddl2 v28.2d, v17.4s, v29.4s
  check 0x4e3f03c8, saddl2 v8.8h, v30.16b, v31.16b
  check 0x0ea029c9, saddlp v9.1d, v14.2s
  check 0x4e202b12, saddlp v18.8h, v24.16b
  check 0x4e303b6a, saddlv h10, v27.16b
  check 0x4e70393b, saddlv s27, v9.8h
  check 0x0eb312bb, saddw v27.2d, v21.2d, v19.2s
  check 0x0e351036, saddw v22.8h, v1.8h, v21.8b
  check 0x4e7f1266, saddw2 v6.4s, v19.4s, v31.8h
  check 0x4e38136c, saddw2 v12.8h, v27.8h, v24.16b
  check 0x5e79d9ba, scvtf h26, h13
  check 0x5e21d9e6, scvtf s6, s15
  check 0x5f1fe5e5, scvtf h5, h15, #0x1
  check 0x5f29e4d2, scvtf s18, s6, #0x17
  check 0x9e620115, scvtf d21, x8
  check 0x9ee20173, scvtf h19, x11
  check 0x1ec2a72d, scvtf h13, w25, #0x17
  check 0x9e02f1ea, scvtf s10, x15, #0x4
  check 0x4e61da8e, scvtf v14.2d, v20.2d
  check 0x4e21da9b, scvtf v27.4s, v20.4s
  check 0x0f20e7cb, scvtf v11.2s, v30.2s, #0x20
  check 0x4f1ae79b, scvtf v27.8h, v28.8h, #0x6
  check 0x0e8f969c, sdot v28.2s, v20.8b, v15.8b
  check 0x4e9f971a, sdot v26.4s, v24.16b, v31.16b
  check 0x0f9de8c2, sdot v2.2s, v6.8b, v29.4b[2]
  check 0x4fa1e904, sdot v4.4s, v8.16b, v1.4b[3]
  check 0x5e0703b2, sha1c q18, s29, v7.4s
  check 0x5e280aa8, sha1h s8, s21
  check 0x5e1f21f0, sha1m q16, s15, v31.4s
  check 0x5e1c1330, sha1p q16, s25, v28.4s
  check 0x5e0b337c, sha1su0 v28.4s, v27.4s, v11.4s
  check 0x5e281b74, sha1su1 v20.4s, v27.4s
  check 0x5e1f4123, sha256h q3, q9, v31.4s
  check 0x5e1c52b2, sha256h2 q18, q21, v28.4s
  check 0x5e282a3e, sha256su0 v30.4s, v17.4s
  check 0x5e1e63d0, sha256su1 v16.4s, v30.4s, v30.4s
  check 0xce6a8186, sha512h q6, q12, v10.2d
  check 0xce70857f, sha512h2 q31, q11, v16.2d
  check 0xcec083cf, sha512su0 v15.2d, v30.2d
  check 0xce7f8a3f, sha512su1 v31.2d, v17.2d, v31.2d
  check 0x0e6e04c2, shadd v2.4h, v6.4h, v14.4h
  check 0x4e6a04ec, shadd v12.8h, v7.8h, v10.8h
  check 0x5f60573b, shl d27, d25, #0x20
  check 0x4f0a54b7, shl v23.16b, v5.16b, #0x2
  check 0x0f125501, shl v1.4h, v8.4h, #0x2
  check 0x2ea13bc8, shll v8.2d, v30.2s, #32
  check 0x2e61392f, shll v15.4s, v9.4h, #16
  check 0x6e613a1f, shll2 v31.4s, v16.8h, #16
  check 0x6e213858, shll2 v24.8h, v2.16b, #8
  check 0x0f278651, shrn v17.2s, v18.2d, #0x19
  check 0x0f0c8656, shrn v22.8b, v18.8h, #0x4
  check 0x4f0e8550, shrn2 v16.16b, v10.8h, #0x2
  check 0x4f238616, shrn2 v22.4s, v16.2d, #0x1d
  check 0x4e21276f, shsub v15.16b, v27.16b, v1.16b
  check 0x4e7f2609, shsub v9.8h, v16.8h, v31.8h
  check 0x7f4d54bc, sli d28, d5, #0xd
  check 0x6f585431, sli v17.2d, v1.2d, #0x18
  check 0x2f1f5599, sli v25.4h, v12.4h, #0xf
  check 0xce79c3a6, sm3partw1 v6.4s, v29.4s, v25.4s
  check 0xce70c49d, sm3partw2 v29.4s, v4.4s, v16.4s
  check 0xce513e64, sm3ss1 v4.4s, v19.4s, v17.4s, v15.4s
  check 0xce50a14e, sm3tt1a v14.4s, v10.4s, v16.s[2]
  check 0xce5e948f, sm3tt1b v15.4s, v4.4s, v30.s[1]
  check 0xce4c990b, sm3tt2a v11.4s, v8.4s, v12.s[1]
  check 0xce459c2a, sm3tt2b v10.4s, v1.4s, v5.s[1]
  check 0xcec086f1, sm4e v17.4s, v23.4s
  check 0xce64ca48, sm4ekey v8.4s, v18.4s, v4.4s
  check 0x4e356437, smax v23.16b, v1.16b, v21.16b
  check 0x4ebf6545, smax v5.4s, v10.4s, v31.4s
  check 0x4e3fa715, smaxp v21.16b, v24.16b, v31.16b
  check 0x0ea4a72f, smaxp v15.2s, v25.2s, v4.2s
  check 0x4e30a8fb, smaxv b27, v7.16b
  check 0x4e70aa26, smaxv h6, v17.8h
  check 0x4e2b6cf9, smin v25.16b, v7.16b, v11.16b
  check 0x4eb66c83, smin v3.4s, v4.4s, v22.4s
  check 0x4e21ae2d, sminp v13.16b, v17.16b, v1.16b
  check 0x0e7fadf6, sminp v22.4h, v15.4h, v31.4h
  check 0x4e71aaed, sminv h13, v23.8h
  check 0x4eb1a92c, sminv s12, v9.4s
  check 0x0eb380d5, smlal v21.2d, v6.2s, v19.2s
  check 0x0e7e83fe, smlal v30.4s, v31.4h, v30.4h
  check 0x0f972a5b, smlal v27.2d, v18.2s, v23.s[2]
  check 0x0f76233d, smlal v29.4s, v25.4h, v6.h[3]
  check 0x4ebf82cf, smlal2 v15.2d, v22.4s, v31.4s
  check 0x4e6780b6, smlal2 v22.4s, v5.8h, v7.8h
  check 0x4fb22a2d, smlal2 v13.2d, v17.4s, v18.s[3]
  check 0x4f4b2ba5, smlal2 v5.4s, v29.8h, v11.h[4]
  check 0x0ea2a370, smlsl v16.2d, v27.2s, v2.2s
  check 0x0e72a3dc, smlsl v28.4s, v30.4h, v18.4h
  check 0x0faf6032, smlsl v18.2d, v1.2s, v15.s[1]
  check 0x0f5460e3, smlsl v3.4s, v7.4h, v4.h[1]
  check 0x4eaba252, smlsl2 v18.2d, v18.4s, v11.4s
  check 0x4e21a241, smlsl2 v1.8h, v18.16b, v1.16b
  check 0x4fa5638c, smlsl2 v12.2d, v28.4s, v5.s[1]
  check 0x4f7962b7, smlsl2 v23.4s, v21.8h, v9.h[3]
  check 0x4e81a5d0, smmla v16.4s, v14.16b, v1.16b
  check 0x0e1d2ecc, smov w12, v22.b[14]
  check 0x4e1c2ef8, smov x24, v23.s[3]
  check 0x0e63c3d4, smull v20.4s, v30.4h, v3.4h
  check 0x0e36c0e1, smull v1.8h, v7.8b, v22.8b
  check 0x0fb8a2ef, smull v15.2d, v23.2s, v24.s[1]
  check 0x0f42ab17, smull v23.4s, v24.4h, v2.h[4]
  check 0x4e65c1dd, smull2 v29.4s, v14.8h, v5.8h
  check 0x4e25c198, smull2 v24.8h, v12.16b, v5.16b
  check 0x4fb1a292, smull2 v18.2d, v20.4s, v17.s[1]
  check 0x4f7ca22a, smull2 v10.4s, v17.8h, v12.h[3]
  check 0x5e607bfd, sqabs h29, h31
  check 0x5ea07b55, sqabs s21, s26
  check 0x4ee07bbe, sqabs v30.2d, v29.2d
  check 0x0e607b47, sqabs v7.4h, v26.4h
  check 0x5e330ecc, sqadd b12, b22, b19
  check 0x5eb10ebf, sqadd s31, s21, s17
  check 0x0eb30de1, sqadd v1.2s, v15.2s, v19.2s
  check 0x0e790ee7, sqadd v7.4h, v23.4h, v25.4h
  check 0x5eab92e2, sqdmlal d2, s23, s11
  check 0x5e789376, sqdmlal s22, h27, h24
  check 0x5fb932a3, sqdmlal d3, s21, v25.s[1]
  check 0x5f6538a2, sqdmlal s2, h5, v5.h[6]
  check 0x0ebf915c, sqdmlal v28.2d, v10.2s, v31.2s
  check 0x0e6c9257, sqdmlal v23.4s, v18.4h, v12.4h
  check 0x0fad30f7, sqdmlal v23.2d, v7.2s, v13.s[1]
  check 0x0f6a3858, sqdmlal v24.4s, v2.4h, v10.h[6]
  check 0x4eac937b, sqdmlal2 v27.2d, v27.4s, v12.4s
  check 0x4e7f93b7, sqdmlal2 v23.4s, v29.8h, v31.8h
  check 0x4f963b0b, sqdmlal2 v11.2d, v24.4s, v22.s[2]
  check 0x4f6230f2, sqdmlal2 v18.4s, v7.8h, v2.h[2]
  check 0x5ebcb228, sqdmlsl d8, s17, s28
  check 0x5e7fb06d, sqdmlsl s13, h3, h31
  check 0x5fbf70fb, sqdmlsl d27, s7, v31.s[1]
  check 0x5f7f71ae, sqdmlsl s14, h13, v15.h[3]
  check 0x0ea2b0d0, sqdmlsl v16.2d, v6.2s, v2.2s
  check 0x0e6eb37e, sqdmlsl v30.4s, v27.4h, v14.4h
  check 0x0f9579f6, sqdmlsl v22.2d, v15.2s, v21.s[2]
  check 0x0f7f7bd6, sqdmlsl v22.4s, v30.4h, v15.h[7]
  check 0x4ebfb33b, sqdmlsl2 v27.2d, v25.4s, v31.4s
  check 0x4e7fb036, sqdmlsl2 v22.4s, v1.8h, v31.8h
  check 0x4fbf7127, sqdmlsl2 v7.2d, v9.4s, v31.s[1]
  check 0x4f617923, sqdmlsl2 v3.4s, v9.8h, v1.h[6]
  check 0x5e74b674, sqdmulh h20, h19, h20
  check 0x5ea8b7ad, sqdmulh s13, s29, s8
  check 0x5f69c37b, sqdmulh h27, h27, v9.h[2]
  check 0x5fbac1d6, sqdmulh s22, s14, v26.s[1]
  check 0x0eb6b641, sqdmulh v1.2s, v18.2s, v22.2s
  check 0x0e69b72b, sqdmulh v11.4h, v25.4h, v9.4h
  check 0x0f76cb05, sqdmulh v5.4h, v24.4h, v6.h[7]
  check 0x4fa5c89d, sqdmulh v29.4s, v4.4s, v5.s[3]
  check 0x5ebfd069, sqdmull d9, s3, s31
  check 0x5e63d231, sqdmull s17, h17, h3
  check 0x5f82badd, sqdmull d29, s22, v2.s[2]
  check 0x5f7fba72, sqdmull s18, h19, v15.h[7]
  check 0x0eb7d101, sqdmull v1.2d, v8.2s, v23.2s
  check 0x0e7fd36e, sqdmull v14.4s, v27.4h, v31.4h
  check 0x0fbbb882, sqdmull v2.2d, v4.2s, v27.s[3]
  check 0x0f4dba64, sqdmull v4.4s, v19.4h, v13.h[4]
  check 0x4ea1d30d, sqdmull2 v13.2d, v24.4s, v1.4s
  check 0x4e7fd049, sqdmull2 v9.4s, v2.8h, v31.8h
  check 0x4fabb148, sqdmull2 v8.2d, v10.4s, v11.s[1]
  check 0x4f51b03a, sqdmull2 v26.4s, v1.8h, v1.h[1]
  check 0x7ee07843, sqneg d3, d2
  check 0x7e607bed, sqneg h13, h31
  check 0x2ea078a3, sqneg v3.2s, v5.2s
  check 0x2e207bb2, sqneg v18.8b, v29.8b
  check 0x7e5685fe, sqrdmlah h30, h15, h22
  check 0x7e9b8755, sqrdmlah s21, s26, s27
  check 0x7f7cd219, sqrdmlah h25, h16, v12.h[3]
  check 0x7fbfd9a9, sqrdmlah s9, s13, v31.s[3]
  check 0x2e9f8650, sqrdmlah v16.2s, v18.2s, v31.2s
  check 0x6e5686b6, sqrdmlah v22.8h, v21.8h, v22.8h
  check 0x2fa8d1ca, sqrdmlah v10.2s, v14.2s, v8.s[1]
  check 0x6f65d88b, sqrdmlah v11.8h, v4.8h, v5.h[6]
  check 0x7e5b8dab, sqrdmlsh h11, h13, h27
  check 0x7e9d8ff0, sqrdmlsh s16, s31, s29
  check 0x7f53fb73, sqrdmlsh h19, h27, v3.h[5]
  check 0x7fbff206, sqrdmlsh s6, s16, v31.s[1]
  check 0x2e4b8e4d, sqrdmlsh v13.4h, v18.4h, v11.4h
  check 0x6e8e8de9, sqrdmlsh v9.4s, v15.4s, v14.4s
  check 0x2fbcf9f6, sqrdmlsh v22.2s, v15.2s, v28.s[3]
  check 0x6f5ff349, sqrdmlsh v9.8h, v26.8h, v15.h[1]
  check 0x7e6fb742, sqrdmulh h2, h26, h15
  check 0x7ebbb4ff, sqrdmulh s31, s7, s27
  check 0x5f5ddb01, sqrdmulh h1, h24, v13.h[5]
  check 0x5f92d9d0, sqrdmulh s16, s14, v18.s[2]
  check 0x2eb0b7ad, sqrdmulh v13.2s, v29.2s, v16.2s
  check 0x6e7fb64d, sqrdmulh v13.8h, v18.8h, v31.8h
  check 0x0f7ddb2f, sqrdmulh v15.4h, v25.4h, v13.h[7]
  check 0x4fa2d1ae, sqrdmulh v14.4s, v13.4s, v2.s[1]
  check 0x5e315f05, sqrshl b5, b24, b17
  check 0x5ee85ccd, sqrshl d13, d6, d8
  check 0x4ea95d83, sqrshl v3.4s, v12.4s, v9.4s
  check 0x4e7f5eea, sqrshl v10.8h, v23.8h, v31.8h
  check 0x5f0d9ca3, sqrshrn b3, h5, #0x3
  check 0x5f259e7b, sqrshrn s27, d19, #0x1b
  check 0x0f1a9fb2, sqrshrn v18.4h, v29.4s, #0x6
  check 0x0f0d9e87, sqrshrn v7.8b, v20.8h, #0x3
  check 0x4f0a9d63, sqrshrn2 v3.16b, v11.8h, #0x6
  check 0x4f2b9c88, sqrshrn2 v8.4s, v4.2d, #0x15
  check 0x7f118d07, sqrshrun h7, s8, #0xf
  check 0x7f278dab, sqrshrun s11, d13, #0x19
  check 0x2f288edb, sqrshrun v27.2s, v22.2d, #0x18
  check 0x2f1d8d15, sqrshrun v21.4h, v8.4s, #0x3
  check 0x6f248d61, sqrshrun2 v1.4s, v11.2d, #0x1c
  check 0x6f1a8f7c, sqrshrun2 v28.8h, v27.4s, #0x6
  check 0x5f5374f5, sqshl d21, d7, #0x13
  check 0x5f2274a8, sqshl s8, s5, #0x2
  check 0x5e3f4c47, sqshl b7, b2, b31
  check 0x5e6c4ce6, sqshl h6, h7, h12
  check 0x4f507551, sqshl v17.2d, v10.2d, #0x10
  check 0x4f3076ab, sqshl v11.4s, v21.4s, #0x10
  check 0x0e774dc5, sqshl v5.4h, v14.4h, v23.4h
  check 0x4e6c4ffd, sqshl v29.8h, v31.8h, v12.8h
  check 0x7f0f656f, sqshlu b15, b11, #0x7
  check 0x7f3566d4, sqshlu s20, s22, #0x15
  check 0x6f7e64e7, sqshlu v7.2d, v7.2d, #0x3e
  check 0x2f17650f, sqshlu v15.4h, v8.4h, #0x7
  check 0x5f0c95a4, sqshrn b4, h13, #0x4
  check 0x5f2095fe, sqshrn s30, d15, #0x20
  check 0x0f24955d, sqshrn v29.2s, v10.2d, #0x1c
  check 0x0f0f94fa, sqshrn v26.8b, v7.8h, #0x1
  check 0x4f099436, sqshrn2 v22.16b, v1.8h, #0x7
  check 0x4f1994df, sqshrn2 v31.8h, v6.4s, #0x7
  check 0x7f1086a2, sqshrun h2, s21, #0x10
  check 0x7f3085c6, sqshrun s6, d14, #0x10
  check 0x2f1a8778, sqshrun v24.4h, v27.4s, #0x6
  check 0x2f0f853d, sqshrun v29.8b, v9.8h, #0x1
  check 0x6f0887f4, sqshrun2 v20.16b, v31.8h, #0x8
  check 0x6f138482, sqshrun2 v2.8h, v4.4s, #0xd
  check 0x5e282d2b, sqsub b11, b9, b8
  check 0x5e782eaa, sqsub h10, h21, h24
  check 0x0ebf2c62, sqsub v2.2s, v3.2s, v31.2s
  check 0x4eb12c9a, sqsub v26.4s, v4.4s, v17.4s
  check 0x5e61494e, sqxtn h14, s10
  check 0x5ea1487e, sqxtn s30, d3
  check 0x0ea14906, sqxtn v6.2s, v8.2d
  check 0x0e614b2d, sqxtn v13.4h, v25.4s
  check 0x4e2149cd, sqxtn2 v13.16b, v14.8h
  check 0x4ea1484e, sqxtn2 v14.4s, v2.2d
  check 0x7e212a1f, sqxtun b31, h16
  check 0x7ea12bce, sqxtun s14, d30
  check 0x2e612a79, sqxtun v25.4h, v19.4s
  check 0x2e2129f2, sqxtun v18.8b, v15.8h
  check 0x6ea1283a, sqxtun2 v26.4s, v1.2d
  check 0x6e612ab6, sqxtun2 v22.8h, v21.4s
  check 0x0ea415b4, srhadd v20.2s, v13.2s, v4.2s
  check 0x4e621736, srhadd v22.8h, v25.8h, v2.8h
  check 0x7f63449e, sri d30, d4, #0x1d
  check 0x6f60468a, sri v10.2d, v20.2d, #0x20
  check 0x6f15471f, sri v31.8h, v24.8h, #0xb
  check 0x5eed5668, srshl d8, d19, d13
  check 0x0e6c54b0, srshl v16.4h, v5.4h, v12.4h
  check 0x4e7f57d7, srshl v23.8h, v30.8h, v31.8h
  check 0x5f7e2525, srshr d5, d9, #0x2
  check 0x4f092665, srshr v5.16b, v19.16b, #0x7
  check 0x4f1f2779, srshr v25.8h, v27.8h, #0x1
  check 0x5f7f3445, srsra d5, d2, #0x1
  check 0x4f5334f6, srsra v22.2d, v7.2d, #0x2d
  check 0x0f1a355c, srsra v28.4h, v10.4h, #0x6
  check 0x5ef347d5, sshl d21, d30, d19
  check 0x4e2344ef, sshl v15.16b, v7.16b, v3.16b
  check 0x0e3f44e4, sshl v4.8b, v7.8b, v31.8b
  check 0x0f3da441, sshll v1.2d, v2.2s, #0x1d
  check 0x0f1ca484, sshll v4.4s, v4.4h, #0xc
  check 0x4f1fa507, sshll2 v7.4s, v8.8h, #0xf
  check 0x4f0ba607, sshll2 v7.8h, v16.16b, #0x3
  check 0x5f50053a, sshr d26, d9, #0x30
  check 0x0f1f07be, sshr v30.4h, v29.4h, #0x1
  check 0x0f08056a, sshr v10.8b, v11.8b, #0x8
  check 0x5f7f151a, ssra d26, d8, #0x1
  check 0x4f20159d, ssra v29.4s, v12.4s, #0x20
  check 0x4f1f1617, ssra v23.8h, v16.8h, #0x1
  check 0x0ebf20bb, ssubl v27.2d, v5.2s, v31.2s
  check 0x0e3d23d0, ssubl v16.8h, v30.8b, v29.8b
  check 0x4ebd226a, ssubl2 v10.2d, v19.4s, v29.4s
  check 0x4e7323d8, ssubl2 v24.4s, v30.8h, v19.8h
  check 0x0ea131cf, ssubw v15.2d, v14.2d, v1.2s
  check 0x0e28302a, ssubw v10.8h, v1.8h, v8.8b
  check 0x4ebf30ba, ssubw2 v26.2d, v5.2d, v31.4s
  check 0x4e2c3202, ssubw2 v2.8h, v16.8h, v12.16b
  check 0x4d0017fb, st1 { v27.b }[13], [sp]
  check 0x4d0093eb, st1 { v11.s }[3], [sp]
  check 0x4d9f5b61, st1 { v1.h }[7], [x27], #2
  check 0x4d9f8346, st1 { v6.s }[2], [x26], #4
  check 0x0d8a0be5, st1 { v5.b }[2], [sp], x10
  check 0x4d9a53ff, st1 { v31.h }[6], [sp], x26
  check 0x4c007ca8, st1 { v8.2d }, [x5]
  check 0x0c007725, st1 { v5.4h }, [x25]
  check 0x0c9f7be7, st1 { v7.2s }, [sp], #8
  check 0x0c9f743c, st1 { v28.4h }, [x1], #8
  check 0x0c8477e9, st1 { v9.4h }, [sp], x4
  check 0x4c81764a, st1 { v10.8h }, [x18], x1
  check 0x0c00a179, st1 { v25.8b, v26.8b }, [x11]
  check 0x4c00a584, st1 { v4.8h, v5.8h }, [x12]
  check 0x0c9fa934, st1 { v20.2s, v21.2s }, [x9], #16
  check 0x0c9fa7ea, st1 { v10.4h, v11.4h }, [sp], #16
  check 0x4c8da10d, st1 { v13.16b, v14.16b }, [x8], x13
  check 0x0c9ca7ed, st1 { v13.4h, v14.4h }, [sp], x28
  check 0x0c006d29, st1 { v9.1d, v10.1d, v11.1d }, [x9]
  check 0x0c006afd, st1 { v29.2s, v30.2s, v31.2s }, [x23]
  check 0x0c9f68d5, st1 { v21.2s, v22.2s, v23.2s }, [x6], #24
  check 0x4c9f6a74, st1 { v20.4s, v21.4s, v22.4s }, [x19], #48
  check 0x4c8e63f4, st1 { v20.16b, v21.16b, v22.16b }, [sp], x14
  check 0x4c956be3, st1 { v3.4s, v4.4s, v5.4s }, [sp], x21
  check 0x0c0025ee, st1 { v14.4h, v15.4h, v16.4h, v17.4h }, [x15]
  check 0x4c002762, st1 { v2.8h, v3.8h, v4.8h, v5.8h }, [x27]
  check 0x4c9f2fe3, st1 { v3.2d, v4.2d, v5.2d, v6.2d }, [sp], #64
  check 0x0c9f2bea, st1 { v10.2s, v11.2s, v12.2s, v13.2s }, [sp], #32
  check 0x4c92220a, st1 { v10.16b, v11.16b, v12.16b, v13.16b }, [x16], x18
  check 0x0c842727, st1 { v7.4h, v8.4h, v9.4h, v10.4h }, [x25], x4
  check 0x4d201fea, st2 { v10.b, v11.b }[15], [sp]
  check 0x4d209381, st2 { v1.s, v2.s }[3], [x28]
  check 0x0dbf5bfd, st2 { v29.h, v30.h }[3], [sp], #4
  check 0x4dbf4a10, st2 { v16.h, v17.h }[5], [x16], #4
  check 0x4da187f2, st2 { v18.d, v19.d }[1], [sp], x1
  check 0x0da593fd, st2 { v29.s, v30.s }[1], [sp], x5
  check 0x4c0083e9, st2 { v9.16b, v10.16b }, [sp]
  check 0x0c00898a, st2 { v10.2s, v11.2s }, [x12]
  check 0x0c9f8be3, st2 { v3.2s, v4.2s }, [sp], #16
  check 0x4c9f870e, st2 { v14.8h, v15.8h }, [x24], #32
  check 0x4c8783e9, st2 { v9.16b, v10.16b }, [sp], x7
  check 0x4c8d8171, st2 { v17.16b, v18.16b }, [x11], x13
  check 0x4d00230d, st3 { v13.b, v14.b, v15.b }[8], [x24]
  check 0x0d006b44, st3 { v4.h, v5.h, v6.h }[1], [x26]
  check 0x4d9fa7e4, st3 { v4.d, v5.d, v6.d }[1], [sp], #24
  check 0x0d9f73fb, st3 { v27.h, v28.h, v29.h }[2], [sp], #6
  check 0x4d9ba475, st3 { v21.d, v22.d, v23.d }[1], [x3], x27
  check 0x0d8cb1a5, st3 { v5.s, v6.s, v7.s }[1], [x13], x12
  check 0x4c0040ad, st3 { v13.16b, v14.16b, v15.16b }, [x5]
  check 0x0c004163, st3 { v3.8b, v4.8b, v5.8b }, [x11]
  check 0x4c9f4ff7, st3 { v23.2d, v24.2d, v25.2d }, [sp], #48
  check 0x0c9f4872, st3 { v18.2s, v19.2s, v20.2s }, [x3], #24
  check 0x0c8849af, st3 { v15.2s, v16.2s, v17.2s }, [x13], x8
  check 0x4c9e47e3, st3 { v3.8h, v4.8h, v5.8h }, [sp], x30
  check 0x4d20a46f, st4 { v15.d, v16.d, v17.d, v18.d }[1], [x3]
  check 0x4d20a3f0, st4 { v16.s, v17.s, v18.s, v19.s }[2], [sp]
  check 0x4dbf23e8, st4 { v8.b, v9.b, v10.b, v11.b }[8], [sp], #4
  check 0x0dbf73a6, st4 { v6.h, v7.h, v8.h, v9.h }[2], [x29], #8
  check 0x4db1a6c6, st4 { v6.d, v7.d, v8.d, v9.d }[1], [x22], x17
  check 0x4db6a3ed, st4 { v13.s, v14.s, v15.s, v16.s }[2], [sp], x22
  check 0x4c000d86, st4 { v6.2d, v7.2d, v8.2d, v9.2d }, [x12]
  check 0x4c0007e0, st4 { v0.8h, v1.8h, v2.8h, v3.8h }, [sp]
  check 0x4c9f0cc4, st4 { v4.2d, v5.2d, v6.2d, v7.2d }, [x6], #64
  check 0x0c9f0389, st4 { v9.8b, v10.8b, v11.8b, v12.8b }, [x28], #32
  check 0x4c9208d7, st4 { v23.4s, v24.4s, v25.4s, v26.4s }, [x6], x18
  check 0x0c9203fa, st4 { v26.8b, v27.8b, v28.8b, v29.8b }, [sp], x18
  check 0x7eff87a1, sub d1, d29, d31
  check 0x2ea286f8, sub v24.2s, v23.2s, v2.2s
  check 0x2e7f85d2, sub v18.4h, v14.4h, v31.4h
  check 0x0ebc606a, subhn v10.2s, v3.2d, v28.2d
  check 0x0e746313, subhn v19.4h, v24.4s, v20.4s
  check 0x4ebc6052, subhn2 v18.4s, v2.2d, v28.2d
  check 0x4e70629c, subhn2 v28.8h, v20.4s, v16.4s
  check 0x0f2efa26, sudot v6.2s, v17.8b, v14.4b[3]
  check 0x4f3ffbf3, sudot v19.4s, v31.16b, v31.4b[3]
  check 0x5ee03a93, suqadd d19, d20
  check 0x5ea03ab0, suqadd s16, s21
  check 0x0ea039da, suqadd v26.2s, v14.2s
  check 0x4e6038e2, suqadd v2.8h, v7.8h
  check 0x4e1303c4, tbl v4.16b, { v30.16b }, v19.16b
  check 0x0e150242, tbl v2.8b, { v18.16b }, v21.8b
  check 0x4e0e2281, tbl v1.16b, { v20.16b, v21.16b }, v14.16b
  check 0x0e1323a2, tbl v2.8b, { v29.16b, v30.16b }, v19.8b
  check 0x4e12437c, tbl v28.16b, { v27.16b, v28.16b, v29.16b }, v18.16b
  check 0x0e134253, tbl v19.8b, { v18.16b, v19.16b, v20.16b }, v19.8b
  check 0x4e1a61d2, tbl v18.16b, { v14.16b, v15.16b, v16.16b, v17.16b }, v26.16b
  check 0x0e0b6104, tbl v4.8b, { v8.16b, v9.16b, v10.16b, v11.16b }, v11.8b
  check 0x4e081361, tbx v1.16b, { v27.16b }, v8.16b
  check 0x0e1611be, tbx v30.8b, { v13.16b }, v22.8b
  check 0x4e1f314d, tbx v13.16b, { v10.16b, v11.16b }, v31.16b
  check 0x0e1f329c, tbx v28.8b, { v20.16b, v21.16b }, v31.8b
  check 0x4e1652ea, tbx v10.16b, { v23.16b, v24.16b, v25.16b }, v22.16b
  check 0x0e015304, tbx v4.8b, { v24.16b, v25.16b, v26.16b }, v1.8b
  check 0x4e197302, tbx v2.16b, { v24.16b, v25.16b, v26.16b, v27.16b }, v25.16b
  check 0x0e017294, tbx v20.8b, { v20.16b, v21.16b, v22.16b, v23.16b }, v1.8b
  check 0x4e1b28d5, trn1 v21.16b, v6.16b, v27.16b
  check 0x4e9728bb, trn1 v27.4s, v5.4s, v23.4s
  check 0x4ec86a2d, trn2 v13.2d, v17.2d, v8.2d
  check 0x0e816a8c, trn2 v12.2s, v20.2s, v1.2s
  check 0x6e2e7e59, uaba v25.16b, v18.16b, v14.16b
  check 0x6eae7e19, uaba v25.4s, v16.4s, v14.4s
  check 0x2eb353e8, uabal v8.2d, v31.2s, v19.2s
  check 0x2e3f5142, uabal v2.8h, v10.8b, v31.8b
  check 0x6eb65143, uabal2 v3.2d, v10.4s, v22.4s
  check 0x6e7f519a, uabal2 v26.4s, v12.8h, v31.8h
  check 0x2ea7760b, uabd v11.2s, v16.2s, v7.2s
  check 0x6ea575ce, uabd v14.4s, v14.4s, v5.4s
  check 0x2eb570ae, uabdl v14.2d, v5.2s, v21.2s
  check 0x2e6670f5, uabdl v21.4s, v7.4h, v6.4h
  check 0x6e7c738c, uabdl2 v12.4s, v28.8h, v28.8h
  check 0x6e3173fe, uabdl2 v30.8h, v31.16b, v17.16b
  check 0x2ea06977, uadalp v23.1d, v11.2s
  check 0x6e206991, uadalp v17.8h, v12.16b
  check 0x2ebf0149, uaddl v9.2d, v10.2s, v31.2s
  check 0x2e72027f, uaddl v31.4s, v19.4h, v18.4h
  check 0x6eaf0198, uaddl2 v24.2d, v12.4s, v15.4s
  check 0x6e320083, uaddl2 v3.8h, v4.16b, v18.16b
  check 0x6ea02b30, uaddlp v16.2d, v25.4s
  check 0x2e6028d1, uaddlp v17.2s, v6.4h
  check 0x2e703aa3, uaddlv s3, v21.4h
  check 0x6e70393a, uaddlv s26, v9.8h
  check 0x2eaf1155, uaddw v21.2d, v10.2d, v15.2s
  check 0x2e6413b7, uaddw v23.4s, v29.4s, v4.4h
  check 0x6ebd1275, uaddw2 v21.2d, v19.2d, v29.4s
  check 0x6e2710e7, uaddw2 v7.8h, v7.8h, v7.16b
  check 0x7e61d82e, ucvtf d14, d1
  check 0x7e21d908, ucvtf s8, s8
  check 0x7f75e496, ucvtf d22, d4, #0xb
  check 0x7f3be4ab, ucvtf s11, s5, #0x5
  check 0x9e630071, ucvtf d17, x3
  check 0x1ee30308, ucvtf h8, w24
  check 0x1ec3ed9f, ucvtf h31, w12, #0x5
  check 0x1e03858c, ucvtf s12, w12, #0x1f
  check 0x6e61db8b, ucvtf v11.2d, v28.2d
  check 0x6e21db38, ucvtf v24.4s, v25.4s
  check 0x2f3fe6ef, ucvtf v15.2s, v23.2s, #0x1
  check 0x2f12e4fd, ucvtf v29.4h, v7.4h, #0xe
  check 0x2e95953e, udot v30.2s, v9.8b, v21.8b
  check 0x6e8f9702, udot v2.4s, v24.16b, v15.16b
  check 0x2fb7e8f7, udot v23.2s, v7.8b, v23.4b[3]
  check 0x6fa8e104, udot v4.4s, v8.16b, v8.4b[1]
  check 0x2ea104be, uhadd v30.2s, v5.2s, v1.2s
  check 0x6e7f0489, uhadd v9.8h, v4.8h, v31.8h
  check 0x2e7f26a6, uhsub v6.4h, v21.4h, v31.4h
  check 0x6e7f24c2, uhsub v2.8h, v6.8h, v31.8h
  check 0x2ea96765, umax v5.2s, v27.2s, v9.2s
  check 0x6ebf64bd, umax v29.4s, v5.4s, v31.4s
  check 0x6e25a574, umaxp v20.16b, v11.16b, v5.16b
  check 0x6e74a717, umaxp v23.8h, v24.8h, v20.8h
  check 0x2e30ab34, umaxv b20, v25.8b
  check 0x6e70a875, umaxv h21, v3.8h
  check 0x6eae6ede, umin v30.4s, v22.4s, v14.4s
  check 0x2e246eb1, umin v17.8b, v21.8b, v4.8b
  check 0x6e37ac9c, uminp v28.16b, v4.16b, v23.16b
  check 0x6ea8af5e, uminp v30.4s, v26.4s, v8.4s
  check 0x6e31aa0b, uminv b11, v16.16b
  check 0x2e71aac4, uminv h4, v22.4h
  check 0x2ea883f7, umlal v23.2d, v31.2s, v8.2s
  check 0x2e218391, umlal v17.8h, v28.8b, v1.8b
  check 0x2faf220f, umlal v15.2d, v16.2s, v15.s[1]
  check 0x2f7f2a8a, umlal v10.4s, v20.4h, v15.h[7]
  check 0x6ead8347, umlal2 v7.2d, v26.4s, v13.4s
  check 0x6e7a8053, umlal2 v19.4s, v2.8h, v26.8h
  check 0x6f8728fe, umlal2 v30.2d, v7.4s, v7.s[2]
  check 0x6f5f29f9, umlal2 v25.4s, v15.8h, v15.h[5]
  check 0x2ebfa3e5, umlsl v5.2d, v31.2s, v31.2s
  check 0x2e36a2f6, umlsl v22.8h, v23.8b, v22.8b
  check 0x2f84697b, umlsl v27.2d, v11.2s, v4.s[2]
  check 0x2f5c687e, umlsl v30.4s, v3.4h, v12.h[5]
  check 0x6eb1a213, umlsl2 v19.2d, v16.4s, v17.4s
  check 0x6e3fa18b, umlsl2 v11.8h, v12.16b, v31.16b
  check 0x6fb5615f, umlsl2 v31.2d, v10.4s, v21.s[1]
  check 0x6f62694b, umlsl2 v11.4s, v10.8h, v2.h[6]
  check 0x6e94a4b6, ummla v22.4s, v5.16b, v20.16b
  check 0x0e193e18, umov w24, v16.b[12]
  check 0x0e0a3e63, umov w3, v19.h[2]
  check 0x2ea5c3ea, umull v10.2d, v31.2s, v5.2s
  check 0x2e63c0a1, umull v1.4s, v5.4h, v3.4h
  check 0x2fa8ab42, umull v2.2d, v26.2s, v8.s[3]
  check 0x2f5aa8d2, umull v18.4s, v6.4h, v10.h[5]
  check 0x6e7cc3c2, umull2 v2.4s, v30.8h, v28.8h
  check 0x6e31c3b2, umull2 v18.8h, v29.16b, v17.16b
  check 0x6fa7a84c, umull2 v12.2d, v2.4s, v7.s[3]
  check 0x6f7ca39f, umull2 v31.4s, v28.8h, v12.h[3]
  check 0x7e2c0ef6, uqadd b22, b23, b12
  check 0x7eb90eff, uqadd s31, s23, s25
  check 0x6ef10f13, uqadd v19.2d, v24.2d, v17.2d
  check 0x2e6e0ff9, uqadd v25.4h, v31.4h, v14.4h
  check 0x7e615e76, uqrshl h22, h19, h1
  check 0x7ead5f69, uqrshl s9, s27, s13
  check 0x6e3b5e98, uqrshl v24.16b, v20.16b, v27.16b
  check 0x2e355e10, uqrshl v16.8b, v16.8b, v21.8b
  check 0x7f0d9ebd, uqrshrn b29, h21, #0x3
  check 0x7f1f9c89, uqrshrn h9, s4, #0x1
  check 0x2f309fcc, uqrshrn v12.2s, v30.2d, #0x10
  check 0x2f1b9fc3, uqrshrn v3.4h, v30.4s, #0x5
  check 0x6f0d9d45, uqrshrn2 v5.16b, v10.8h, #0x3
  check 0x6f3f9e36, uqrshrn2 v22.4s, v17.2d, #0x1
  check 0x7f0c7481, uqshl b1, b4, #0x4
  check 0x7f357446, uqshl s6, s2, #0x15
  check 0x7e2d4dfc, uqshl b28, b15, b13
  check 0x7ef54da3, uqshl d3, d13, d21
  check 0x6f7f753d, uqshl v29.2d, v9.2d, #0x3f
  check 0x2f36773b, uqshl v27.2s, v25.2s, #0x16
  check 0x6e384e4e, uqshl v14.16b, v18.16b, v24.16b
  check 0x6e7a4e59, uqshl v25.8h, v18.8h, v26.8h
  check 0x7f089551, uqshrn b17, h10, #0x8
  check 0x7f2f96ec, uqshrn s12, d23, #0x11
  check 0x2f2c953b, uqshrn v27.2s, v9.2d, #0x14
  check 0x2f1c94c3, uqshrn v3.4h, v6.4s, #0x4
  check 0x6f0c971a, uqshrn2 v26.16b, v24.8h, #0x4
  check 0x6f2a952b, uqshrn2 v11.4s, v9.2d, #0x16
  check 0x7ee12ce2, uqsub d2, d7, d1
  check 0x7eab2fb6, uqsub s22, s29, s11
  check 0x6ea82c48, uqsub v8.4s, v2.4s, v8.4s
  check 0x6e612e71, uqsub v17.8h, v19.8h, v1.8h
  check 0x7e2149ad, uqxtn b13, h13
  check 0x7ea14995, uqxtn s21, d12
  check 0x2ea14849, uqxtn v9.2s, v2.2d
  check 0x2e21494f, uqxtn v15.8b, v10.8h
  check 0x6e214b53, uqxtn2 v19.16b, v26.8h
  check 0x6ea148e8, uqxtn2 v8.4s, v7.2d
  check 0x0ea1cbab, urecpe v11.2s, v29.2s
  check 0x4ea1ca36, urecpe v22.4s, v17.4s
  check 0x2e7817b9, urhadd v25.4h, v29.4h, v24.4h
  check 0x2e2c1752, urhadd v18.8b, v26.8b, v12.8b
  check 0x7ef056f4, urshl d20, d23, d16
  check 0x2e225770, urshl v16.8b, v27.8b, v2.8b
  check 0x6e7f54bd, urshl v29.8h, v5.8h, v31.8h
  check 0x7f5c2664, urshr d4, d19, #0x24
  check 0x2f1827cb, urshr v11.4h, v30.4h, #0x8
  check 0x6f3626a1, urshr v1.4s, v21.4s, #0xa
  check 0x2ea1c92b, ursqrte v11.2s, v9.2s
  check 0x6ea1c875, ursqrte v21.4s, v3.4s
  check 0x7f5f3759, ursra d25, d26, #0x21
  check 0x6f4c3616, ursra v22.2d, v16.2d, #0x34
  check 0x2f1f3744, ursra v4.4h, v26.4h, #0x1
  check 0x0e9b9e14, usdot v20.2s, v16.8b, v27.8b
  check 0x4e989c43, usdot v3.4s, v2.16b, v24.16b
  check 0x0f8ef8d2, usdot v18.2s, v6.8b, v14.4b[2]
  check 0x4f97fbfe, usdot v30.4s, v31.16b, v23.4b[2]
  check 0x7ee547eb, ushl d11, d31, d5
  check 0x2e73477b, ushl v27.4h, v27.4h, v19.4h
  check 0x2e3f4621, ushl v1.8b, v17.8b, v31.8b
  check 0x2f1da546, ushll v6.4s, v10.4h, #0xd
  check 0x2f0ea757, ushll v23.8h, v26.8b, #0x6
  check 0x6f28a591, ushll2 v17.2d, v12.4s, #0x8
  check 0x6f19a432, ushll2 v18.4s, v1.8h, #0x9
  check 0x7f7b0790, ushr d16, d28, #0x5
  check 0x6f66068b, ushr v11.2d, v20.2d, #0x1a
  check 0x6f140555, ushr v21.8h, v10.8h, #0xc
  check 0x4e87ad44, usmmla v4.4s, v10.16b, v7.16b
  check 0x7e203b5b, usqadd b27, b26
  check 0x7e603a7c, usqadd h28, h19
  check 0x6ee03a08, usqadd v8.2d, v16.2d
  check 0x2ea03908, usqadd v8.2s, v8.2s
  check 0x7f6617a7, usra d7, d29, #0x1a
  check 0x6f0c1482, usra v2.16b, v4.16b, #0x4
  check 0x2f1a17bb, usra v27.4h, v29.4h, #0x6
  check 0x2ea62327, usubl v7.2d, v25.2s, v6.2s
  check 0x2e6722d3, usubl v19.4s, v22.4h, v7.4h
  check 0x6e78210e, usubl2 v14.4s, v8.8h, v24.8h
  check 0x6e282303, usubl2 v3.8h, v24.16b, v8.16b
  check 0x2ebf323b, usubw v27.2d, v17.2d, v31.2s
  check 0x2e7f3162, usubw v2.4s, v11.4s, v31.4h
  check 0x6eb832b1, usubw2 v17.2d, v21.2d, v24.4s
  check 0x6e7d30eb, usubw2 v11.4s, v7.4s, v29.8h
  check 0x0e8d1b85, uzp1 v5.2s, v28.2s, v13.2s
  check 0x4e581a28, uzp1 v8.8h, v17.8h, v24.8h
  check 0x4e05591a, uzp2 v26.16b, v8.16b, v5.16b
  check 0x0e0f5a7e, uzp2 v30.8b, v19.8b, v15.8b
  check 0xce9f220c, xar v12.2d, v16.2d, v31.2d, #0x8
  check 0x0ea12846, xtn v6.2s, v2.2d
  check 0x0e2128da, xtn v26.8b, v6.8h
  check 0x4e212a67, xtn2 v7.16b, v19.8h
  check 0x4ea12835, xtn2 v21.4s, v1.2d
  check 0x4e0238a2, zip1 v2.16b, v5.16b, v2.16b
  check 0x4e43399b, zip1 v27.8h, v12.8h, v3.8h
  check 0x0e557a1d, zip2 v29.4h, v16.4h, v21.4h
  check 0x0e057ba1, zip2 v1.8b, v29.8b, v5.8b
.globl assembled_end
assembled_end:
