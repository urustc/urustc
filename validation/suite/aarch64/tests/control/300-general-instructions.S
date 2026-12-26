// Each line has an instruction and the word it assembles to. The program
// compares the two sections.
.arch armv8.9-a+memtag+rcpc3+lse128+ls64+gcs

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
  check 0x5ac02000, abs w0, w0
  check 0x5ac02354, abs w20, w26
  check 0xdac02000, abs x0, x0
  check 0x1a130326, adc w6, w25, w19
  check 0x9a1c028e, adc x14, x20, x28
  check 0x3a140371, adcs w17, w27, w20
  check 0xba19033b, adcs x27, x25, x25
  check 0x8b2273ff, add sp, sp, x2, lsl #4
  check 0x1136f3f9, add w25, wsp, #0xdbc
  check 0x8b2263e0, add x0, sp, x2
  check 0xd1001020, add x0, x1, #-4
  check 0x91400420, add x0, x1, #1, lsl #12
  check 0x91400420, add x0, x1, #4096
  check 0x8b220020, add x0, x1, w2, uxtb
  check 0x8b221020, add x0, x1, w2, uxtb #4
  check 0x8b227020, add x0, x1, x2, uxtx #4
  check 0x8b1a01a4, add x4, x13, x26
  check 0x91bc3a3f, addg sp, x17, #0x3c0, #0xe
  check 0x919037f7, addg x23, sp, #0x100, #0xd
  check 0xab250d9c, adds x28, x12, w5, uxtb #3
  check 0xab9f60de, adds x30, x6, xzr, asr #24
  check 0x925adc62, and x2, x3, #0xffffffc03fffffff
  check 0x8ac4d6ff, and xzr, x23, x4, ror #53
  check 0x6a1a13bd, ands w29, w29, w26, lsl #4
  check 0x6a1f54a6, ands w6, w5, wzr, lsl #21
  check 0x13187d4f, asr w15, w10, #24
  check 0x9364fdcb, asr x11, x14, #36
  check 0xd5087940, at s1e1a, x0
  check 0xd5087800, at s1e1r, x0
  check 0xd508793c, at s1e1wp, x28
  check 0xd50c780f, at s1e2r, x15
  check 0xd50c7820, at s1e2w, x0
  check 0xd50e7820, at s1e3w, x0
  check 0xdac11800, autda x0, x0
  check 0xdac11be3, autda x3, sp
  check 0xdac11c00, autdb x0, x0
  check 0xdac13be0, autdza x0
  check 0xdac13fe0, autdzb x0
  check 0xdac11000, autia x0, x0
  check 0xd503219f, autia1716
  check 0xd50323bf, autiasp
  check 0xd503239f, autiaz
  check 0xdac11400, autib x0, x0
  check 0xd50321df, autib1716
  check 0xd50323ff, autibsp
  check 0xd50323df, autibz
  check 0xdac133e0, autiza x0
  check 0xdac137e0, autizb x0
  check 0xd500405f, axflag
  check 0x54000010, bc.eq .
  check 0x331d0fe1, bfc w1, #3, #4
  check 0x331c3ffb, bfc w27, #4, #16
  check 0xb340ffe0, bfc x0, #0, #64
  check 0xb34103e1, bfc x1, #63, #1
  check 0xb370bfec, bfc x12, #16, #48
  check 0x331f0683, bfi w3, w20, #1, #2
  check 0xb360229f, bfi xzr, x20, #32, #9
  check 0x331368c9, bfxil w9, w6, #19, #8
  check 0xb35783ff, bfxil xzr, xzr, #23, #10
  check 0x0aea67e0, bic w0, wzr, w10, ror #25
  check 0x9278dc20, bic x0, x1, #0xff
  check 0x8a220c20, bic x0, x1, x2, lsl #3
  check 0x8a7fa1ab, bic x11, x13, xzr, lsr #40
  check 0x6a7063f2, bics w18, wzr, w16, lsr #24
  check 0xea220020, bics x0, x1, x2
  check 0xea798fed, bics x13, xzr, x25, lsr #35
  check 0xd73f0800, blraa x0, x0
  check 0xd73f08f1, blraa x7, x17
  check 0xd63f081f, blraaz x0
  check 0xd73f0c00, blrab x0, x0
  check 0xd63f0c1f, blrabz x0
  check 0xd71f081f, braa x0, sp
  check 0xd71f0800, braa x0, x0
  check 0xd61f081f, braaz x0
  check 0xd71f0c1f, brab x0, sp
  check 0xd71f0f6d, brab x27, x13
  check 0xd61f0c1f, brabz x0
  check 0xd438ee60, brk #0xc773
  check 0xd43d3ae0, brk #0xe9d7
  check 0x88ab7fc0, cas w11, w0, [x30]
  check 0xc8be7f17, cas x30, x23, [x24]
  check 0x88e07fd2, casa w0, w18, [x30]
  check 0x88fe7da7, casa w30, w7, [x13]
  check 0x08e07d0c, casab w0, w12, [x8]
  check 0x08e07c73, casab w0, w19, [x3]
  check 0x48f07f9b, casah w16, w27, [x28]
  check 0x48f77dad, casah w23, w13, [x13]
  check 0x88edfd6b, casal w13, w11, [x11]
  check 0xc8f5fedb, casal x21, x27, [x22]
  check 0x08f1fcd7, casalb w17, w23, [x6]
  check 0x08e5fee6, casalb w5, w6, [x23]
  check 0x48ecffe7, casalh w12, w7, [sp]
  check 0x48fafc14, casalh w26, w20, [x0]
  check 0x08a07c7f, casb w0, wzr, [x3]
  check 0x08b17fad, casb w17, w13, [x29]
  check 0x48bb7c93, cash w27, w19, [x4]
  check 0x48a87f83, cash w8, w3, [x28]
  check 0x88b1fdc2, casl w17, w2, [x14]
  check 0xc8a7fc02, casl x7, x2, [x0]
  check 0x08a2fead, caslb w2, w13, [x21]
  check 0x08bbff04, caslb w27, w4, [x24]
  check 0x48a0fdc2, caslh w0, w2, [x14]
  check 0x48a0fcc7, caslh w0, w7, [x6]
  check 0x48207f44, casp x0, x1, x4, x5, [x26]
  check 0x48327dac, casp x18, x19, x12, x13, [x13]
  check 0x08607fc2, caspa w0, w1, w2, w3, [x30]
  check 0x08787fe2, caspa w24, w25, w2, w3, [sp]
  check 0x086cfd14, caspal w12, w13, w20, w21, [x8]
  check 0x4878fe60, caspal x24, x25, x0, x1, [x19]
  check 0x083afc46, caspl w26, w27, w6, w7, [x2]
  check 0x4820fcc6, caspl x0, x1, x6, x7, [x6]
  check 0x3a411000, ccmn w0, w1, #0, ne
  check 0x3a44e224, ccmn w17, w4, #0x4, al
  check 0xba45abc5, ccmn x30, #0x5, #0x5, ge
  check 0xfa5fe80f, ccmp x0, #31, #15, al
  check 0xfa49dacc, ccmp x22, #0x9, #0xc, le
  check 0xfa4b6b41, ccmp x26, #0xb, #0x1, vs
  check 0xd500401f, cfinv
  check 0xd50b7380, cfp rctx, x0
  check 0xd503251f, chkfeat x16
  check 0x1a9e77cc, cinc w12, w30, vs
  check 0x1a8a7557, cinc w23, w10, vs
  check 0x9a811420, cinc x0, x1, eq
  check 0x5a8b6175, cinv w21, w11, vc
  check 0x5a998337, cinv w23, w25, ls
  check 0xd50322df, clrbhb
  check 0xd503335f, clrex #3
  check 0x2b2feb9f, cmn w28, w15, sxtx #2
  check 0xb100101f, cmn x0, #4
  check 0xab5f7dff, cmn x15, xzr, lsr #31
  check 0x6b010c1f, cmp w0, w1, lsl #3
  check 0x7100b0bf, cmp w5, #0x2c
  check 0xb100101f, cmp x0, #-4
  check 0xeb21c01f, cmp x0, w1, sxtw
  check 0xeb54d65f, cmp x18, x20, lsr #53
  check 0x5a97b6e4, cneg w4, w23, ge
  check 0xda9776f0, cneg x16, x23, vs
  check 0x5ac01c00, cnt w0, w0
  check 0x5ac01e2b, cnt w11, w17
  check 0x5ac01ed2, cnt w18, w22
  check 0xd50b73c0, cosp rctx, x0
  check 0xd50b73e0, cpp rctx, x0
  check 0x19810440, cpyfe [x0]!, [x1]!, x2!
  check 0x19850766, cpyfe [x6]!, [x5]!, x27!
  check 0x199dc4eb, cpyfen [x11]!, [x29]!, x7!
  check 0x198686cf, cpyfern [x15]!, [x6]!, x22!
  check 0x199d2696, cpyfert [x22]!, [x29]!, x20!
  check 0x198ce681, cpyfertn [x1]!, [x12]!, x20!
  check 0x198ca4f7, cpyfertrn [x23]!, [x12]!, x7!
  check 0x19806516, cpyfertwn [x22]!, [x0]!, x8!
  check 0x199e3518, cpyfet [x24]!, [x30]!, x8!
  check 0x1983f5f1, cpyfetn [x17]!, [x3]!, x15!
  check 0x1996754b, cpyfetwn [x11]!, [x22]!, x10!
  check 0x19964543, cpyfewn [x3]!, [x22]!, x10!
  check 0x199e169c, cpyfewt [x28]!, [x30]!, x20!
  check 0x1985d7a1, cpyfewtn [x1]!, [x5]!, x29!
  check 0x198095c7, cpyfewtrn [x7]!, [x0]!, x14!
  check 0x198454fd, cpyfewtwn [x29]!, [x4]!, x7!
  check 0x19410440, cpyfm [x0]!, [x1]!, x2!
  check 0x1955063c, cpyfm [x28]!, [x21]!, x17!
  check 0x1947c52b, cpyfmn [x11]!, [x7]!, x9!
  check 0x194b871e, cpyfmrn [x30]!, [x11]!, x24!
  check 0x19432624, cpyfmrt [x4]!, [x3]!, x17!
  check 0x195be7c8, cpyfmrtn [x8]!, [x27]!, x30!
  check 0x1940a70e, cpyfmrtrn [x14]!, [x0]!, x24!
  check 0x1947374a, cpyfmt [x10]!, [x7]!, x26!
  check 0x194ff568, cpyfmtn [x8]!, [x15]!, x11!
  check 0x1953b5e8, cpyfmtrn [x8]!, [x19]!, x15!
  check 0x19527723, cpyfmtwn [x3]!, [x18]!, x25!
  check 0x195b443c, cpyfmwn [x28]!, [x27]!, x1!
  check 0x1940169d, cpyfmwt [x29]!, [x0]!, x20!
  check 0x1952d780, cpyfmwtn [x0]!, [x18]!, x28!
  check 0x19489539, cpyfmwtrn [x25]!, [x8]!, x9!
  check 0x19565425, cpyfmwtwn [x5]!, [x22]!, x1!
  check 0x19010440, cpyfp [x0]!, [x1]!, x2!
  check 0x1900057b, cpyfp [x27]!, [x0]!, x11!
  check 0x1901c440, cpyfpn [x0]!, [x1]!, x2!
  check 0x1913c5cb, cpyfpn [x11]!, [x19]!, x14!
  check 0x19018440, cpyfprn [x0]!, [x1]!, x2!
  check 0x19188427, cpyfprn [x7]!, [x24]!, x1!
  check 0x19012440, cpyfprt [x0]!, [x1]!, x2!
  check 0x19042782, cpyfprt [x2]!, [x4]!, x28!
  check 0x1901e440, cpyfprtn [x0]!, [x1]!, x2!
  check 0x191de4e1, cpyfprtn [x1]!, [x29]!, x7!
  check 0x1901a440, cpyfprtrn [x0]!, [x1]!, x2!
  check 0x1915a759, cpyfprtrn [x25]!, [x21]!, x26!
  check 0x19016440, cpyfprtwn [x0]!, [x1]!, x2!
  check 0x190b6593, cpyfprtwn [x19]!, [x11]!, x12!
  check 0x19013440, cpyfpt [x0]!, [x1]!, x2!
  check 0x190c376e, cpyfpt [x14]!, [x12]!, x27!
  check 0x1901f440, cpyfptn [x0]!, [x1]!, x2!
  check 0x191bf430, cpyfptn [x16]!, [x27]!, x1!
  check 0x1901b440, cpyfptrn [x0]!, [x1]!, x2!
  check 0x1915b77e, cpyfptrn [x30]!, [x21]!, x27!
  check 0x19017440, cpyfptwn [x0]!, [x1]!, x2!
  check 0x19007472, cpyfptwn [x18]!, [x0]!, x3!
  check 0x19014440, cpyfpwn [x0]!, [x1]!, x2!
  check 0x191046cf, cpyfpwn [x15]!, [x16]!, x22!
  check 0x19011440, cpyfpwt [x0]!, [x1]!, x2!
  check 0x191a1668, cpyfpwt [x8]!, [x26]!, x19!
  check 0x1901d440, cpyfpwtn [x0]!, [x1]!, x2!
  check 0x1907d444, cpyfpwtn [x4]!, [x7]!, x2!
  check 0x19019440, cpyfpwtrn [x0]!, [x1]!, x2!
  check 0x190795b1, cpyfpwtrn [x17]!, [x7]!, x13!
  check 0x19015440, cpyfpwtwn [x0]!, [x1]!, x2!
  check 0x190456e7, cpyfpwtwn [x7]!, [x4]!, x23!
  check 0x1d010440, cpyp [x0]!, [x1]!, x2!
  check 0x1acd42c1, crc32b w1, w22, w13
  check 0x1adb42f5, crc32b w21, w23, w27
  check 0x1ac05156, crc32cb w22, w10, w0
  check 0x1ac953c6, crc32cb w6, w30, w9
  check 0x1adc57ab, crc32ch w11, w29, w28
  check 0x1ad557b6, crc32ch w22, w29, w21
  check 0x1ad3594a, crc32cw w10, w10, w19
  check 0x1acd5a55, crc32cw w21, w18, w13
  check 0x9adf5c2d, crc32cx w13, w1, xzr
  check 0x9ad35c2e, crc32cx w14, w1, x19
  check 0x1ad1460f, crc32h w15, w16, w17
  check 0x1ac34576, crc32h w22, w11, w3
  check 0x1ac24a03, crc32w w3, w16, w2
  check 0x1ac04b05, crc32w w5, w24, w0
  check 0x9adf4c3d, crc32x w29, w1, xzr
  check 0x9ad04f09, crc32x w9, w24, x16
  check 0xd503229f, csdb
  check 0x1a8f92a2, csel w2, w21, w15, ls
  check 0x9a80b1fa, csel x26, x15, x0, lt
  check 0x1a9f37e0, cset w0, cs
  check 0x9a9f47fe, cset x30, pl
  check 0x5a9f23f4, csetm w20, lo
  check 0x5a9f83e6, csetm w6, ls
  check 0x1a98258b, csinc w11, w12, w24, hs
  check 0x1a82655a, csinc w26, w10, w2, vs
  check 0x5a82e1e1, csinv w1, w15, w2, al
  check 0x5a9f6214, csinv w20, w16, wzr, vs
  check 0x5a9b9491, csneg w17, w4, w27, ls
  check 0xda85a511, csneg x17, x8, x5, ge
  check 0x5ac01800, ctz w0, w0
  check 0x5ac01a7f, ctz wzr, w19
  check 0xdac01ba9, ctz x9, x29
  check 0xd50b7ca1, dc cgdvap, x1
  check 0xd50b7e29, dc civac, x9
  check 0xd50b7420, dc zva, x0
  check 0xd4a00001, dcps1
  check 0xd4a0fc01, dcps1 #0x7e0
  check 0xd4b844c1, dcps1 #0xc226
  check 0xd4a00002, dcps2
  check 0xd4bf2f42, dcps2 #0xf97a
  check 0xd4a73c83, dcps3 #0x39e4
  check 0xd4a00023, dcps3 #1
  check 0xd50320df, dgh
  check 0xd50339bf, dmb ishld
  check 0xd5033abf, dmb ishst
  check 0xd6bf03e0, drps
  check 0xd5033b9f, dsb #11
  check 0xd503323f, dsb #16
  check 0xd503363f, dsb #20
  check 0xd5033a3f, dsb #24
  check 0xd5033e3f, dsb #28
  check 0xd5033b9f, dsb ish
  check 0xd5033a3f, dsb ishnxs
  check 0xd503363f, dsb nshnxs
  check 0xd503323f, dsb oshnxs
  check 0xd5033f9f, dsb sy
  check 0xd5033e3f, dsb synxs
  check 0xd50b73a0, dvp rctx, x0
  check 0x4a3f378c, eon w12, w28, wzr, lsl #13
  check 0x4a7f0214, eon w20, w16, wzr, lsr #0
  check 0xca220020, eon x0, x1, x2
  check 0x52051c09, eor w9, w0, #0xf8000007
  check 0x5202e73f, eor wsp, w25, #0xcccccccc
  check 0xd69f0bff, eretaa
  check 0xd69f0fff, eretab
  check 0xd503221f, esb
  check 0x13800000, extr w0, w0, w0, #0
  check 0x93c0fc00, extr x0, x0, x0, #63
  check 0x93df4442, extr x2, x2, xzr, #0x11
  check 0x93c41bfb, extr x27, xzr, x4, #0x6
  check 0xd503227f, gcsb dsync
  check 0x9ac815eb, gmi x11, x15, x8
  check 0x9adf17ff, gmi xzr, sp, xzr
  check 0xd503229f, hint #20
  check 0xd503245f, hint #34
  check 0xd4400000, hlt #0
  check 0xd453a340, hlt #0x9d1a
  check 0xd441d420, hlt #0xea1
  check 0xd4400020, hlt #1
  check 0xd40b0542, hvc #0x582a
  check 0xd41fd922, hvc #0xfec9
  check 0xd508751f, ic iallu
  check 0xd50b7520, ic ivau, x0
  check 0x9acb1213, irg x19, x16, x11
  check 0x9ad910de, irg x30, x6, x25
  check 0xd5033fdf, isb
  check 0xd5033fdf, isb sy
  check 0xf83fd000, ld64b x0, [x0]
  check 0xb839006c, ldadd w25, w12, [x3]
  check 0xf83f02db, ldadd xzr, x27, [x22]
  check 0xb8a201bf, ldadda w2, wzr, [x13]
  check 0xb8bc03d6, ldadda w28, w22, [x30]
  check 0x38be0019, ldaddab w30, w25, [x0]
  check 0x38a4016f, ldaddab w4, w15, [x11]
  check 0x78b70309, ldaddah w23, w9, [x24]
  check 0x78ba000b, ldaddah w26, w11, [x0]
  check 0xf8f1002b, ldaddal x17, x11, [x1]
  check 0xf8e30153, ldaddal x3, x19, [x10]
  check 0x38e801cb, ldaddalb w8, w11, [x14]
  check 0x38ff00fa, ldaddalb wzr, w26, [x7]
  check 0x78ef024a, ldaddalh w15, w10, [x18]
  check 0x78e20135, ldaddalh w2, w21, [x9]
  check 0x382203c5, ldaddb w2, w5, [x30]
  check 0x383702af, ldaddb w23, w15, [x21]
  check 0x7831008f, ldaddh w17, w15, [x4]
  check 0x783b0276, ldaddh w27, w22, [x19]
  check 0xb8750118, ldaddl w21, w24, [x8]
  check 0xb86500bc, ldaddl w5, w28, [x5]
  check 0x387000db, ldaddlb w16, w27, [x6]
  check 0x387e0044, ldaddlb w30, w4, [x2]
  check 0x78600180, ldaddlh w0, w0, [x12]
  check 0x78790229, ldaddlh w25, w9, [x17]
  check 0xb8bfc000, ldapr w0, [x0]
  check 0x99c00820, ldapr w0, [x1], #4
  check 0x99c008bf, ldapr wzr, [x5], #4
  check 0xf8bfc000, ldapr x0, [x0]
  check 0xd9c00820, ldapr x0, [x1], #8
  check 0xd9c008b1, ldapr x17, [x5], #8
  check 0x38bfc000, ldaprb w0, [x0]
  check 0x38bfc23a, ldaprb w26, [x17]
  check 0x78bfc000, ldaprh w0, [x0]
  check 0x78bfc323, ldaprh w3, [x25]
  check 0x78bfc0a5, ldaprh w5, [x5]
  check 0x99400000, ldapur w0, [x0]
  check 0x995fd3b9, ldapur w25, [x29, #-0x3]
  check 0x995f603f, ldapur wzr, [x1, #-0xa]
  check 0xd9500000, ldapur x0, [x0, #-256]
  check 0x19400000, ldapurb w0, [x0]
  check 0x19409215, ldapurb w21, [x16, #0x9]
  check 0x1941217f, ldapurb wzr, [x11, #0x12]
  check 0x59400000, ldapurh w0, [x0]
  check 0x5948d22b, ldapurh w11, [x17, #0x8d]
  check 0x594503bf, ldapurh wzr, [x29, #0x50]
  check 0x19c00000, ldapursb w0, [x0]
  check 0x19800000, ldapursb x0, [x0]
  check 0x198002bb, ldapursb x27, [x21]
  check 0x199341fe, ldapursb x30, [x15, #-0xcc]
  check 0x59df93e0, ldapursh w0, [sp, #-0x7]
  check 0x59c00000, ldapursh w0, [x0]
  check 0x59c00324, ldapursh w4, [x25]
  check 0x59800000, ldapursh x0, [x0]
  check 0x99800000, ldapursw x0, [x0]
  check 0x9982929e, ldapursw x30, [x20, #0x29]
  check 0x999960a4, ldapursw x4, [x5, #-0x6a]
  check 0x88dffffa, ldar w26, [sp]
  check 0x88dffe7f, ldar wzr, [x19]
  check 0x08dffc06, ldarb w6, [x0]
  check 0x08dffe29, ldarb w9, [x17]
  check 0x48dfffff, ldarh wzr, [sp]
  check 0x48dffc1f, ldarh wzr, [x0]
  check 0xc87ffeca, ldaxp x10, xzr, [x22]
  check 0xc87fff67, ldaxp x7, xzr, [x27]
  check 0x885ffe60, ldaxr w0, [x19]
  check 0xc85ffd23, ldaxr x3, [x9]
  check 0x085ffcfc, ldaxrb w28, [x7]
  check 0x085ffe1f, ldaxrb wzr, [x16]
  check 0x485ffff0, ldaxrh w16, [sp]
  check 0x485ffe7f, ldaxrh wzr, [x19]
  check 0xb82413a5, ldclr w4, w5, [x29]
  check 0xf82012f9, ldclr x0, x25, [x23]
  check 0xb8a3113a, ldclra w3, w26, [x9]
  check 0xf8ac11c1, ldclra x12, x1, [x14]
  check 0x38b4124c, ldclrab w20, w12, [x18]
  check 0x38a413ee, ldclrab w4, w14, [sp]
  check 0x78a01399, ldclrah w0, w25, [x28]
  check 0x78bc13c6, ldclrah w28, w6, [x30]
  check 0xb8ff133f, ldclral wzr, wzr, [x25]
  check 0xf8e91198, ldclral x9, x24, [x12]
  check 0x38e510ea, ldclralb w5, w10, [x7]
  check 0x38ff1255, ldclralb wzr, w21, [x18]
  check 0x78f112a9, ldclralh w17, w9, [x21]
  check 0x78fb13a6, ldclralh w27, w6, [x29]
  check 0x382a13ea, ldclrb w10, w10, [sp]
  check 0x383f1377, ldclrb wzr, w23, [x27]
  check 0x783312cc, ldclrh w19, w12, [x22]
  check 0x783f10b6, ldclrh wzr, w22, [x5]
  check 0xb86a1321, ldclrl w10, w1, [x25]
  check 0xf86010ee, ldclrl x0, x14, [x7]
  check 0x386c1381, ldclrlb w12, w1, [x28]
  check 0x386210bc, ldclrlb w2, w28, [x5]
  check 0x786012ea, ldclrlh w0, w10, [x23]
  check 0x787f116e, ldclrlh wzr, w14, [x11]
  check 0x19211040, ldclrp x0, x1, [x2]
  check 0x192d10d1, ldclrp x17, x13, [x6]
  check 0x19a01104, ldclrpa x4, x0, [x8]
  check 0x19eb1388, ldclrpal x8, x11, [x28]
  check 0x1978133a, ldclrpl x26, x24, [x25]
  check 0xb8202189, ldeor w0, w9, [x12]
  check 0xf82523a3, ldeor x5, x3, [x29]
  check 0xf8a0227a, ldeora x0, x26, [x19]
  check 0xf8bf22cd, ldeora xzr, x13, [x22]
  check 0x38b722c2, ldeorab w23, w2, [x22]
  check 0x38a82067, ldeorab w8, w7, [x3]
  check 0x78b420cc, ldeorah w20, w12, [x6]
  check 0x78bf2119, ldeorah wzr, w25, [x8]
  check 0xb8e021e6, ldeoral w0, w6, [x15]
  check 0xf8ff2350, ldeoral xzr, x16, [x26]
  check 0x38e4228d, ldeoralb w4, w13, [x20]
  check 0x38ff22e3, ldeoralb wzr, w3, [x23]
  check 0x78ef210a, ldeoralh w15, w10, [x8]
  check 0x78f02291, ldeoralh w16, w17, [x20]
  check 0x382d22ec, ldeorb w13, w12, [x23]
  check 0x383e23c6, ldeorb w30, w6, [x30]
  check 0x78202177, ldeorh w0, w23, [x11]
  check 0x783f2097, ldeorh wzr, w23, [x4]
  check 0xb86c2095, ldeorl w12, w21, [x4]
  check 0xf87f21de, ldeorl xzr, x30, [x14]
  check 0x38602052, ldeorlb w0, w18, [x2]
  check 0x38612203, ldeorlb w1, w3, [x16]
  check 0x786020e8, ldeorlh w0, w8, [x7]
  check 0x787b20fb, ldeorlh w27, w27, [x7]
  check 0xd96f9376, ldg x22, [x27, #0xf90]
  check 0xd970c0df, ldg xzr, [x6, #-0xf40]
  check 0x99411800, ldiapp w0, w1, [x0]
  check 0x99410840, ldiapp w0, w1, [x2], #8
  check 0x995f0b0a, ldiapp w10, wzr, [x24], #8
  check 0xd9411800, ldiapp x0, x1, [x0]
  check 0xd9410840, ldiapp x0, x1, [x2], #16
  check 0xd94509df, ldiapp xzr, x5, [x14], #16
  check 0x88df7c00, ldlar w0, [x0]
  check 0x88df7c23, ldlar w3, [x1]
  check 0x88df7edf, ldlar wzr, [x22]
  check 0xc8df7c00, ldlar x0, [x0]
  check 0x08df7c00, ldlarb w0, [x0]
  check 0x08df7fea, ldlarb w10, [sp]
  check 0x08df7e5f, ldlarb wzr, [x18]
  check 0x48df7c00, ldlarh w0, [x0]
  check 0x48df7c21, ldlarh w1, [x1]
  check 0x48df7ff6, ldlarh w22, [sp]
  check 0x286c33d1, ldnp w17, w12, [x30, #-0xa0]
  check 0xa843bb5f, ldnp xzr, x14, [x26, #0x38]
  check 0xa8effd8a, ldp x10, xzr, [x12], #-0x108
  check 0xa94cefed, ldp x13, x27, [sp, #0xc8]
  check 0x69400400, ldpsw x0, x1, [x0]
  check 0x69600440, ldpsw x0, x1, [x2, #-256]
  check 0x69c10440, ldpsw x0, x1, [x2, #8]!
  check 0x68c10440, ldpsw x0, x1, [x2], #8
  check 0x69e6fdd3, ldpsw x19, xzr, [x14, #-0xcc]!
  check 0x696ca3f7, ldpsw x23, x8, [sp, #-0x9c]
  check 0xb8625820, ldr w0, [x1, w2, uxtw #2]
  check 0xb8624820, ldr w0, [x1, w2, uxtw]
  check 0xf8626820, ldr x0, [x1, x2, lsl #0]
  check 0xf8627820, ldr x0, [x1, x2, lsl #3]
  check 0xf87fffe0, ldraa x0, [sp, #-8]!
  check 0xf8200400, ldraa x0, [x0]
  check 0xf86007e1, ldraa x1, [sp, #-4096]
  check 0xf83ffc41, ldraa x1, [x2, #4088]!
  check 0xf83f8445, ldraa x5, [x2, #0xfc0]
  check 0xf8272c5f, ldraa xzr, [x2, #0x390]!
  check 0xf8a00400, ldrab x0, [x0]
  check 0xf8a01c01, ldrab x1, [x0, #8]!
  check 0xf8fffd52, ldrab x18, [x10, #-0x8]!
  check 0xf8f0e429, ldrab x9, [x1, #-0x790]
  check 0x3862d820, ldrb w0, [x1, w2, sxtw #0]
  check 0x3862c820, ldrb w0, [x1, w2, sxtw]
  check 0x38627820, ldrb w0, [x1, x2, lsl #0]
  check 0x38626820, ldrb w0, [x1, x2]
  check 0x38634999, ldrb w25, [x12, w3, uxtw]
  check 0x396e8bfa, ldrb w26, [sp, #0xba2]
  check 0x7862e820, ldrh w0, [x1, x2, sxtx]
  check 0x78745915, ldrh w21, [x8, w20, uxtw #1]
  check 0x78605918, ldrh w24, [x8, w0, uxtw #1]
  check 0x38835cd4, ldrsb x20, [x6, #0x35]!
  check 0x38aada19, ldrsb x25, [x16, w10, sxtw #0]
  check 0x78eeeb20, ldrsh w0, [x25, x14, sxtx]
  check 0x78f568a8, ldrsh w8, [x5, x21]
  check 0xb8b35a96, ldrsw x22, [x20, w19, uxtw #2]
  check 0xb82d3160, ldset w13, w0, [x11]
  check 0xb83b319b, ldset w27, w27, [x12]
  check 0xb8a33222, ldseta w3, w2, [x17]
  check 0xb8a733fe, ldseta w7, w30, [sp]
  check 0x38b0326d, ldsetab w16, w13, [x19]
  check 0x38a831ca, ldsetab w8, w10, [x14]
  check 0x78ab31d1, ldsetah w11, w17, [x14]
  check 0x78ba32b7, ldsetah w26, w23, [x21]
  check 0xb8e8339d, ldsetal w8, w29, [x28]
  check 0xf8f330be, ldsetal x19, x30, [x5]
  check 0x38e03348, ldsetalb w0, w8, [x26]
  check 0x38ef31db, ldsetalb w15, w27, [x14]
  check 0x78ed32c3, ldsetalh w13, w3, [x22]
  check 0x78f431b8, ldsetalh w20, w24, [x13]
  check 0x3820328c, ldsetb w0, w12, [x20]
  check 0x38343103, ldsetb w20, w3, [x8]
  check 0x782030e4, ldseth w0, w4, [x7]
  check 0x78223370, ldseth w2, w16, [x27]
  check 0xb87f31e0, ldsetl wzr, w0, [x15]
  check 0xf87b33b9, ldsetl x27, x25, [x29]
  check 0x387d328e, ldsetlb w29, w14, [x20]
  check 0x38643201, ldsetlb w4, w1, [x16]
  check 0x78603289, ldsetlh w0, w9, [x20]
  check 0x78613132, ldsetlh w1, w18, [x9]
  check 0x19213040, ldsetp x0, x1, [x2]
  check 0x19373151, ldsetp x17, x23, [x10]
  check 0x19a13398, ldsetpa x24, x1, [x28]
  check 0x19e13040, ldsetpal x0, x1, [x2]
  check 0x19f2338b, ldsetpal x11, x18, [x28]
  check 0x196e33ec, ldsetpl x12, x14, [sp]
  check 0xb83643ea, ldsmax w22, w10, [sp]
  check 0xf83e4169, ldsmax x30, x9, [x11]
  check 0xb8b141aa, ldsmaxa w17, w10, [x13]
  check 0xb8a94208, ldsmaxa w9, w8, [x16]
  check 0x38ba41f2, ldsmaxab w26, w18, [x15]
  check 0x38bf428f, ldsmaxab wzr, w15, [x20]
  check 0x78b74257, ldsmaxah w23, w23, [x18]
  check 0x78bd42b2, ldsmaxah w29, w18, [x21]
  check 0xb8fd43df, ldsmaxal w29, wzr, [x30]
  check 0xf8e64233, ldsmaxal x6, x19, [x17]
  check 0x38e14181, ldsmaxalb w1, w1, [x12]
  check 0x38ff4350, ldsmaxalb wzr, w16, [x26]
  check 0x78e04098, ldsmaxalh w0, w24, [x4]
  check 0x78ff42e4, ldsmaxalh wzr, w4, [x23]
  check 0x382a4120, ldsmaxb w10, w0, [x9]
  check 0x38264101, ldsmaxb w6, w1, [x8]
  check 0x783c4288, ldsmaxh w28, w8, [x20]
  check 0x783e41c0, ldsmaxh w30, w0, [x14]
  check 0xb86c40c1, ldsmaxl w12, w1, [x6]
  check 0xf87840a6, ldsmaxl x24, x6, [x5]
  check 0x38604222, ldsmaxlb w0, w2, [x17]
  check 0x387f40f9, ldsmaxlb wzr, w25, [x7]
  check 0x78614311, ldsmaxlh w1, w17, [x24]
  check 0x787b43e5, ldsmaxlh w27, w5, [sp]
  check 0xb83f521b, ldsmin wzr, w27, [x16]
  check 0xf82050b2, ldsmin x0, x18, [x5]
  check 0xb8bf5059, ldsmina wzr, w25, [x2]
  check 0xf8a0524f, ldsmina x0, x15, [x18]
  check 0x38a151f9, ldsminab w1, w25, [x15]
  check 0x38be50c8, ldsminab w30, w8, [x6]
  check 0x78ac5087, ldsminah w12, w7, [x4]
  check 0x78b053e4, ldsminah w16, w4, [sp]
  check 0xf8e15018, ldsminal x1, x24, [x0]
  check 0xf8f45027, ldsminal x20, x7, [x1]
  check 0x38f951d6, ldsminalb w25, w22, [x14]
  check 0x38ff5033, ldsminalb wzr, w19, [x1]
  check 0x78e2521a, ldsminalh w2, w26, [x16]
  check 0x78e45159, ldsminalh w4, w25, [x10]
  check 0x382b534d, ldsminb w11, w13, [x26]
  check 0x383f5147, ldsminb wzr, w7, [x10]
  check 0x782052ed, ldsminh w0, w13, [x23]
  check 0x783152c2, ldsminh w17, w2, [x22]
  check 0xb8605209, ldsminl w0, w9, [x16]
  check 0xb87252f1, ldsminl w18, w17, [x23]
  check 0x386f50e7, ldsminlb w15, w7, [x7]
  check 0x38695326, ldsminlb w9, w6, [x25]
  check 0x7870527a, ldsminlh w16, w26, [x19]
  check 0x787d53eb, ldsminlh w29, w11, [sp]
  check 0xf8579923, ldtr x3, [x9, #-0x87]
  check 0xf8402909, ldtr x9, [x8, #0x2]
  check 0x3849abeb, ldtrb w11, [sp, #0x9a]
  check 0x385fe9bf, ldtrb wzr, [x13, #-0x2]
  check 0x78543bfb, ldtrh w27, [sp, #-0xbd]
  check 0x7855db3f, ldtrh wzr, [x25, #-0xa3]
  check 0x38c00800, ldtrsb w0, [x0]
  check 0x38cd3844, ldtrsb w4, [x2, #0xd3]
  check 0x38800800, ldtrsb x0, [x0]
  check 0x3890e97f, ldtrsb xzr, [x11, #-0xf2]
  check 0x78c00800, ldtrsh w0, [x0]
  check 0x78800800, ldtrsh x0, [x0]
  check 0x7887dbf2, ldtrsh x18, [sp, #0x7d]
  check 0x78929be4, ldtrsh x4, [sp, #-0xd7]
  check 0xb8800800, ldtrsw x0, [x0]
  check 0xb89f68f9, ldtrsw x25, [x7, #-0xa]
  check 0xb88bd89f, ldtrsw xzr, [x4, #0xbd]
  check 0xf82962be, ldumax x9, x30, [x21]
  check 0xf83f61cd, ldumax xzr, x13, [x14]
  check 0xb8bf6284, ldumaxa wzr, w4, [x20]
  check 0xf8b961d2, ldumaxa x25, x18, [x14]
  check 0x38b96015, ldumaxab w25, w21, [x0]
  check 0x38bc6280, ldumaxab w28, w0, [x20]
  check 0x78aa63e3, ldumaxah w10, w3, [sp]
  check 0x78bb626a, ldumaxah w27, w10, [x19]
  check 0xb8ec6335, ldumaxal w12, w21, [x25]
  check 0xf8f762c4, ldumaxal x23, x4, [x22]
  check 0x38e56356, ldumaxalb w5, w22, [x26]
  check 0x38ff6070, ldumaxalb wzr, w16, [x3]
  check 0x78e063bc, ldumaxalh w0, w28, [x29]
  check 0x78ff638c, ldumaxalh wzr, w12, [x28]
  check 0x383761f7, ldumaxb w23, w23, [x15]
  check 0x38246388, ldumaxb w4, w8, [x28]
  check 0x783a60c5, ldumaxh w26, w5, [x6]
  check 0x783f63b7, ldumaxh wzr, w23, [x29]
  check 0xf87a6099, ldumaxl x26, x25, [x4]
  check 0xf86760fb, ldumaxl x7, x27, [x7]
  check 0x387061b6, ldumaxlb w16, w22, [x13]
  check 0x387f60a2, ldumaxlb wzr, w2, [x5]
  check 0x78776367, ldumaxlh w23, w7, [x27]
  check 0x787f607b, ldumaxlh wzr, w27, [x3]
  check 0xb820702e, ldumin w0, w14, [x1]
  check 0xb83473a0, ldumin w20, w0, [x29]
  check 0xb8bf71ac, ldumina wzr, w12, [x13]
  check 0xf8bf7339, ldumina xzr, x25, [x25]
  check 0x38a0731e, lduminab w0, w30, [x24]
  check 0x38bf732a, lduminab wzr, w10, [x25]
  check 0x78a072f8, lduminah w0, w24, [x23]
  check 0x78bd7104, lduminah w29, w4, [x8]
  check 0xb8e07273, lduminal w0, w19, [x19]
  check 0xf8e07349, lduminal x0, x9, [x26]
  check 0x38e571c6, lduminalb w5, w6, [x14]
  check 0x38ff7150, lduminalb wzr, w16, [x10]
  check 0x78ee72af, lduminalh w14, w15, [x21]
  check 0x78f671bd, lduminalh w22, w29, [x13]
  check 0x38317091, lduminb w17, w17, [x4]
  check 0x382670ee, lduminb w6, w14, [x7]
  check 0x78227017, lduminh w2, w23, [x0]
  check 0x783f73d5, lduminh wzr, w21, [x30]
  check 0xb8717352, lduminl w17, w18, [x26]
  check 0xb87f72b7, lduminl wzr, w23, [x21]
  check 0x386072d9, lduminlb w0, w25, [x22]
  check 0x386170ef, lduminlb w1, w15, [x7]
  check 0x787c7211, lduminlh w28, w17, [x16]
  check 0x78687013, lduminlh w8, w19, [x0]
  check 0xb859c0df, ldur wzr, [x6, #-0x64]
  check 0xf85ff3d3, ldur x19, [x30, #-0x1]
  check 0x384f01c6, ldurb w6, [x14, #0xf0]
  check 0x384ed13f, ldurb wzr, [x9, #0xed]
  check 0x785483e7, ldurh w7, [sp, #-0xb8]
  check 0x785f527f, ldurh wzr, [x19, #-0xb]
  check 0x38ccb183, ldursb w3, [x12, #0xcb]
  check 0x38df60e3, ldursb w3, [x7, #-0xa]
  check 0x788ef3f7, ldursh x23, [sp, #0xef]
  check 0x7895f2bf, ldursh xzr, [x21, #-0xa1]
  check 0xb8999197, ldursw x23, [x12, #-0x67]
  check 0xb88c5086, ldursw x6, [x4, #0xc5]
  check 0xc87f7d36, ldxp x22, xzr, [x9]
  check 0xc87f1a78, ldxp x24, x6, [x19]
  check 0x885f7fe0, ldxr w0, [sp]
  check 0x885f7fc8, ldxr w8, [x30]
  check 0x085f7e3f, ldxrb wzr, [x17]
  check 0x085f7e7f, ldxrb wzr, [x19]
  check 0x485f7d5f, ldxrh wzr, [x10]
  check 0x485f7e1f, ldxrh wzr, [x16]
  check 0x531d720b, lsl w11, w16, #3
  check 0x9ac020b0, lsl x16, x5, x0
  check 0xd351fdd5, lsr x21, x14, #17
  check 0xd374fd49, lsr x9, x10, #52
  check 0x1b1817fd, madd w29, wzr, w24, w5
  check 0x9b093b9f, madd xzr, x28, x9, x14
  check 0x9b1ffd03, mneg x3, x8, xzr
  check 0x9b1ffffe, mneg x30, xzr, xzr
  check 0xb2401fff, mov sp, #0xff
  check 0x52bfffe0, mov w0, #0xffff0000
  check 0x12b60848, mov w8, #0x4fbdffff
  check 0x320003ff, mov wsp, #1
  check 0x92800000, mov x0, #-1
  check 0xd2bfffe0, mov x0, #0xffff0000
  check 0xd29ef310, mov x16, #0xf798
  check 0x72a00020, movk w0, #1, lsl #16
  check 0xf28b04b1, movk x17, #0x5825
  check 0xf2bfbb3f, movk xzr, #0xfdd9, lsl #16
  check 0x92c0001d, movn x29, #0x0, lsl #32
  check 0x92a00007, movn x7, #0x0, lsl #16
  check 0xd2e00020, movz x0, #1, lsl #48
  check 0xd53be040, mrs x0, cntvct_el0
  check 0xd53b0020, mrs x0, ctr_el0
  check 0xd5384240, mrs x0, currentel
  check 0xd53b00e0, mrs x0, dczid_el0
  check 0xd53b4400, mrs x0, fpcr
  check 0xd53b4420, mrs x0, fpsr
  check 0xd5380600, mrs x0, id_aa64isar0_el1
  check 0xd5380000, mrs x0, midr_el1
  check 0xd53b4200, mrs x0, nzcv
  check 0xd53be980, mrs x0, pmevcntr12_el0
  check 0xd53b4200, mrs x0, s3_3_c4_c2_0
  check 0xd53bd040, mrs x0, tpidr_el0
  check 0xd53bd060, mrs x0, tpidrro_el0
  check 0xd520a14d, mrs x13, s0_0_c10_c1_2
  check 0xd526195b, mrs x27, s0_6_c1_c9_2
  check 0xd53e37a3, mrs x3, afgdtp13_el3
  check 0xd5383663, mrs x3, afgdtp3_el1
  check 0xd53d3943, mrs x3, afgdtu10_el12
  check 0xd53c39c3, mrs x3, afgdtu14_el2
  check 0xd53d39e3, mrs x3, afgdtu15_el12
  check 0xd53c3883, mrs x3, afgdtu4_el2
  check 0xd5390023, mrs x3, clidr_el1
  check 0xd5300683, mrs x3, dbgbvr6_el1
  check 0xd5300ee3, mrs x3, dbgwcr14_el1
  check 0xd53b2523, mrs x3, gcspr_el0
  check 0xd53c2343, mrs x3, hdbssbr_el2
  check 0xd538cf63, mrs x3, icc_ppi_priorityr11_el1
  check 0xd53cc963, mrs x3, ich_ap1r3_el2
  check 0xd53cca43, mrs x3, ich_ppi_enabler0_el2
  check 0xd5389aa3, mrs x3, pmbmar_el1
  check 0xd53beb43, mrs x3, pmevcntr26_el0
  check 0xd53b9c63, mrs x3, pmovsclr_el0
  check 0xd5389a83, mrs x3, pmsdsfr_el1
  check 0xd538a283, mrs x3, por_el1
  check 0xd533e183, mrs x3, spmevcntr12_el0
  check 0xd53e4043, mrs x3, stindex_el3
  check 0xd5389b23, mrs x3, trbptr_el1
  check 0xd5310e03, mrs x3, trcccctlr
  check 0xd53173e3, mrs x3, trcdevtype
  check 0xd53105c3, mrs x3, trcidr13
  check 0xd5311043, mrs x3, trcssccr0
  check 0xd5313423, mrs x3, trcvmidcvr2
  check 0xd53d2003, mrs x3, ttbr0_el12
  check 0xd51c3743, msr afgdtp10_el2, x3
  check 0xd51c3943, msr afgdtu10_el2, x3
  check 0xd51839a3, msr afgdtu13_el1, x3
  check 0xd51ca303, msr amair_el2, x3
  check 0xd51bdca3, msr amevcntr15_el0, x3
  check 0xd51bdf63, msr amevtyper111_el0, x3
  check 0xd51ce103, msr cnthctl_el2, x3
  check 0xd51ce323, msr cnthv_ctl_el2, x3
  check 0xd50342df, msr daifset, #2
  check 0xd51b42a3, msr dit, x3
  check 0xd51d4023, msr elr_el12, x3
  check 0xd51e5203, msr esr_el3, x3
  check 0xd51833c3, msr fgdtp14_el1, x3
  check 0xd51e33c3, msr fgdtp14_el3, x3
  check 0xd51d33e3, msr fgdtp15_el12, x3
  check 0xd51832e3, msr fgdtp7_el1, x3
  check 0xd51c3463, msr fgdtu3_el2, x3
  check 0xd51c34c3, msr fgdtu6_el2, x3
  check 0xd51c3503, msr fgdtu8_el2, x3
  check 0xd518cd23, msr icc_ppi_cactiver1_el1, x3
  check 0xd51ccc03, msr ich_lr0_el2, x3
  check 0xd51ccc43, msr ich_lr2_el2, x3
  check 0xd51ccc83, msr ich_lr4_el2, x3
  check 0xd51cce43, msr ich_ppi_priorityr2_el2, x3
  check 0xd51ccf03, msr ich_ppi_priorityr8_el2, x3
  check 0xd51d21e3, msr ldstt_el12, x3
  check 0xd51b4200, msr nzcv, x0
  check 0xd51ca243, msr pire0_el2, x3
  check 0xd51beb43, msr pmevcntr26_el0, x3
  check 0xd51bec83, msr pmevtyper4_el0, x3
  check 0xd51bece3, msr pmevtyper7_el0, x3
  check 0xd518f1bf, msr s3_0_c15_c1_5, xzr
  check 0xd51cf16c, msr s3_4_c15_c1_3, x12
  check 0xd513e663, msr spmevfilt2r3_el0, x3
  check 0xd51d2763, msr tcr2mask_el12, x3
  check 0xd51827c3, msr tcralias_el1, x3
  check 0xd51cd003, msr tpidr3_el2, x3
  check 0xd51bd041, msr tpidr_el0, x1
  check 0xd5112263, msr trcacatr9, x3
  check 0xd5112803, msr trcacvr4, x3
  check 0xd51124c3, msr trcdvcmr1, x3
  check 0xd5112ce3, msr trcdvcmr7, x3
  check 0xd5112883, msr trcdvcvr2, x3
  check 0xd5111a23, msr trcrsctlr26, x3
  check 0xd5110a03, msr trcrsr, x3
  check 0xd5110d03, msr trcsyncpr, x3
  check 0xd5113223, msr trcvmidcvr1, x3
  check 0xd51da2e3, msr tttbrp_el12, x3
  check 0x9b0d962c, msub x12, x17, x13, x5
  check 0x9b00f5f7, msub x23, x15, x0, x29
  check 0x1b137c2b, mul w11, w1, w19
  check 0x1b1c7f59, mul w25, w26, w28
  check 0x9b027c20, mul x0, x1, x2
  check 0x2a2003e0, mvn w0, w0
  check 0x2ab80ff9, mvn w25, w24, asr #3
  check 0xaae2ffe1, mvn x1, x2, ror #63
  check 0xaabf33f9, mvn x25, xzr, asr #12
  check 0x4b007fe0, neg w0, w0, lsl #31
  check 0xcb010fe0, neg x0, x1, lsl #3
  check 0xcb9f4ffb, neg x27, xzr, asr #19
  check 0x6b0103e0, negs w0, w1
  check 0xeb4fcffd, negs x29, x15, lsr #51
  check 0xeb9f2fe8, negs x8, xzr, asr #11
  check 0x5a0b03ea, ngc w10, w11
  check 0x2aa20c20, orn w0, w1, w2, asr #3
  check 0xaa2a01fe, orn x30, x15, x10
  check 0xaa203dff, orn xzr, x15, x0, lsl #15
  check 0xaa5f084e, orr x14, x2, xzr, lsr #2
  check 0xaa88dfe4, orr x4, xzr, x8, asr #55
  check 0xdac10800, pacda x0, x0
  check 0xdac10c00, pacdb x0, x0
  check 0xdac12be0, pacdza x0
  check 0xdac12fe0, pacdzb x0
  check 0x9ac03000, pacga x0, x0, x0
  check 0x9ac03101, pacga x1, x8, x0
  check 0x9add3191, pacga x17, x12, x29
  check 0xdac10000, pacia x0, x0
  check 0xd503211f, pacia1716
  check 0xd503233f, paciasp
  check 0xd503231f, paciaz
  check 0xdac107e0, pacib x0, sp
  check 0xd503215f, pacib1716
  check 0xd503237f, pacibsp
  check 0xd503235f, pacibz
  check 0xdac123e0, paciza x0
  check 0xdac127e0, pacizb x0
  check 0xf9800018, prfm #24, [x0]
  check 0xf89f8000, prfm pldl1keep, [x0, #-8]
  check 0xf9808000, prfm pldl1keep, [x0, #256]
  check 0xf8807000, prfm pldl1keep, [x0, #7]
  check 0xf9800006, prfm pldslckeep, [x0]
  check 0xf9a4bff5, prfm pstl3strm, [sp, #0x4978]
  check 0xf88eb2d9, prfum #0x19, [x22, #0xeb]
  check 0xf8800000, prfum pldl1keep, [x0]
  check 0xf88cd0ee, prfum plislckeep, [x7, #0xcd]
  check 0xf89ff3f5, prfum pstl3strm, [sp, #-1]
  check 0xd503349f, pssbb
  check 0x5ac00285, rbit w5, w20
  check 0xdac00115, rbit x21, x8
  check 0xd65f0bff, retaa
  check 0xd65f0fff, retab
  check 0x5ac006a2, rev16 w2, w21
  check 0xdac004ed, rev16 x13, x7
  check 0xba000400, rmif x0, #0, #0
  check 0xba1f8425, rmif x1, #0x3f, #0x5
  check 0xba1f842f, rmif x1, #63, #15
  check 0xba1f848c, rmif x4, #0x3f, #0xc
  check 0x13804415, ror w21, w0, #0x11
  check 0x93dc8b87, ror x7, x28, #0x22
  check 0xd50330ff, sb
  check 0xda0a011b, sbc x27, x8, x10
  check 0xda1c0167, sbc x7, x11, x28
  check 0x7a00002a, sbcs w10, w1, w0
  check 0x7a170308, sbcs w8, w24, w23
  check 0x131f07fa, sbfiz w26, wzr, #1, #2
  check 0x935f4a4e, sbfiz x14, x18, #33, #19
  check 0x9341c3f9, sbfx x25, xzr, #1, #48
  check 0x9355853f, sbfx xzr, x9, #21, #13
  check 0x1ac00c00, sdiv w0, w0, w0
  check 0x1ac70ce9, sdiv w9, w7, w7
  check 0x9ad60f7a, sdiv x26, x27, x22
  check 0x19c28420, sete [x0]!, x1!, x2
  check 0x19c08448, sete [x8]!, x2!, x0
  check 0x19cba4a0, seten [x0]!, x5!, x11
  check 0x19c39417, setet [x23]!, x0!, x3
  check 0x19dcb50d, setetn [x13]!, x8!, x28
  check 0x3a00480d, setf16 w0
  check 0x3a004b4d, setf16 w26
  check 0x3a00080d, setf8 w0
  check 0x1ddf8420, setge [x0]!, x1!, xzr
  check 0x1dc24420, setgm [x0]!, x1!, x2
  check 0x1dc20420, setgp [x0]!, x1!, x2
  check 0x19c24420, setm [x0]!, x1!, x2
  check 0x19d1467d, setm [x29]!, x19!, x17
  check 0x19df66e6, setmn [x6]!, x23!, xzr
  check 0x19da55f2, setmt [x18]!, x15!, x26
  check 0x19d27488, setmtn [x8]!, x4!, x18
  check 0x19c20420, setp [x0]!, x1!, x2
  check 0x19df0782, setp [x2]!, x28!, xzr
  check 0x19c22420, setpn [x0]!, x1!, x2
  check 0x19c026a7, setpn [x7]!, x21!, x0
  check 0x19c21420, setpt [x0]!, x1!, x2
  check 0x19d81721, setpt [x1]!, x25!, x24
  check 0x19c23420, setptn [x0]!, x1!, x2
  check 0x9b200000, smaddl x0, w0, w0, x0
  check 0x9b3d6f3f, smaddl xzr, w25, w29, x27
  check 0x9b3f2bdf, smaddl xzr, w30, wzr, x10
  check 0x11c00000, smax w0, w0, #0
  check 0x1ac06000, smax w0, w0, w0
  check 0x11c2e342, smax w2, w26, #-0x48
  check 0x91c20041, smax x1, x2, #-128
  check 0x9aca63f9, smax x25, xzr, x10
  check 0xd40034e3, smc #0x1a7
  check 0xd41e5d63, smc #0xf2eb
  check 0x11c80000, smin w0, w0, #0
  check 0x1ac06800, smin w0, w0, w0
  check 0x1ac66be9, smin w9, wzr, w6
  check 0x91c9faf8, smin x24, x23, #0x7e
  check 0x9b20fc00, smnegl x0, w0, w0
  check 0x9b38fcb7, smnegl x23, w5, w24
  check 0x9b2bfdc5, smnegl x5, w14, w11
  check 0x9b208000, smsubl x0, w0, w0, x0
  check 0x9b3fbb60, smsubl x0, w27, wzr, x14
  check 0x9b2ff141, smsubl x1, w10, w15, x28
  check 0x9b407c00, smulh x0, x0, x0
  check 0x9b5f7e54, smulh x20, x18, xzr
  check 0x9b467d7f, smulh xzr, x11, x6
  check 0x9b207c00, smull x0, w0, w0
  check 0x9b307db5, smull x21, w13, w16
  check 0x9b207f9b, smull x27, w28, w0
  check 0xd503309f, ssbb
  check 0xd9b1de5f, st2g sp, [x18, #-0xe30]!
  check 0xd9a07844, st2g x4, [x2, #0x70]
  check 0xf83f9000, st64b x0, [x0]
  check 0xf820b000, st64bv x0, x0, [x0]
  check 0xf820b372, st64bv x0, x18, [x27]
  check 0xf83db20c, st64bv x29, x12, [x16]
  check 0xf820a000, st64bv0 x0, x0, [x0]
  check 0xf820a0ae, st64bv0 x0, x14, [x5]
  check 0xf820a172, st64bv0 x0, x18, [x11]
  check 0x783e017f, staddh w30, [x11]
  check 0x382121df, steorb w1, [x14]
  check 0x383323bf, steorb w19, [x29]
  check 0xd9201c20, stg x0, [x1, #16]!
  check 0xd93fd7d3, stg x19, [x30], #-0x30
  check 0xd92ebbf5, stg x21, [sp, #0xeb0]
  check 0x690040a9, stgp x9, x16, [x5]
  check 0x69001ebf, stgp xzr, x7, [x21]
  check 0x99011800, stilp w0, w1, [x0]
  check 0x99010840, stilp w0, w1, [x2, #-8]!
  check 0x990709b2, stilp w18, w7, [x13, #-8]!
  check 0xd9011800, stilp x0, x1, [x0]
  check 0xd9010840, stilp x0, x1, [x2, #-16]!
  check 0xd91f0a75, stilp x21, xzr, [x19, #-16]!
  check 0x889f7c00, stllr w0, [x0]
  check 0x889f7f0c, stllr w12, [x24]
  check 0x889f7c05, stllr w5, [x0]
  check 0xc89f7c00, stllr x0, [x0]
  check 0x089f7c00, stllrb w0, [x0]
  check 0x089f7fea, stllrb w10, [sp]
  check 0x089f7d7f, stllrb wzr, [x11]
  check 0x489f7c00, stllrh w0, [x0]
  check 0x489f7eb9, stllrh w25, [x21]
  check 0x489f7f89, stllrh w9, [x28]
  check 0x99800820, stlr w0, [x1, #-4]!
  check 0x889ffd7f, stlr wzr, [x11]
  check 0x889ffcbf, stlr wzr, [x5]
  check 0xd9800820, stlr x0, [x1, #-8]!
  check 0x089ffff4, stlrb w20, [sp]
  check 0x089ffe3f, stlrb wzr, [x17]
  check 0x489ffd72, stlrh w18, [x11]
  check 0x489fff26, stlrh w6, [x25]
  check 0x99000000, stlur w0, [x0]
  check 0xd90ff000, stlur x0, [x0, #255]
  check 0xd91a13f7, stlur x23, [sp, #-0x5f]
  check 0xd900c3fa, stlur x26, [sp, #0xc]
  check 0x19000000, stlurb w0, [x0]
  check 0x1915b3f3, stlurb w19, [sp, #-0xa5]
  check 0x190001f6, stlurb w22, [x15]
  check 0x59000000, stlurh w0, [x0]
  check 0x590e5156, stlurh w22, [x10, #0xe5]
  check 0x591fe088, stlurh w8, [x4, #-0x2]
  check 0xc83da5b6, stlxp w29, x22, x9, [x13]
  check 0xc80efea6, stlxr w14, x6, [x21]
  check 0xc815fffa, stlxr w21, x26, [sp]
  check 0x080cfffe, stlxrb w12, w30, [sp]
  check 0x081ffed9, stlxrb wzr, w25, [x22]
  check 0x4802fffc, stlxrh w2, w28, [sp]
  check 0x481cfd5e, stlxrh w28, w30, [x10]
  check 0xa80077fa, stnp x26, x29, [sp]
  check 0xa80059e8, stnp x8, x22, [x15]
  check 0xa9007860, stp x0, x30, [x3]
  check 0xa9affa6c, stp x12, x30, [x19, #-0x108]!
  check 0xb93923ea, str w10, [sp, #0x3920]
  check 0xf81f043f, str xzr, [x1], #-0x10
  check 0x38306942, strb w2, [x10, x16]
  check 0x380ba65f, strb wzr, [x18], #0xba
  check 0x7825cb0b, strh w11, [x24, w5, sxtw]
  check 0x783f7ab8, strh w24, [x21, xzr, lsl #1]
  check 0xb83e30bf, stset w30, [x5]
  check 0x7820315f, stseth w0, [x10]
  check 0x7860437f, stsmaxlh w0, [x27]
  check 0x383c503f, stsminb w28, [x1]
  check 0x782c515f, stsminh w12, [x10]
  check 0xf866511f, stsminl x6, [x8]
  check 0xb8155b52, sttr w18, [x26, #-0xab]
  check 0xf81c69ca, sttr x10, [x14, #-0x3a]
  check 0x380eea06, sttrb w6, [x16, #0xee]
  check 0x381278bf, sttrb wzr, [x5, #-0xd9]
  check 0x78161bf2, sttrh w18, [sp, #-0x9f]
  check 0x7800e8d3, sttrh w19, [x6, #0xe]
  check 0xb87f62bf, stumaxl wzr, [x21]
  check 0x386d617f, stumaxlb w13, [x11]
  check 0x787b621f, stumaxlh w27, [x16]
  check 0xb819b3f1, stur w17, [sp, #-0x65]
  check 0xf81be05f, stur xzr, [x2, #-0x42]
  check 0x38000126, sturb w6, [x9]
  check 0x3800125f, sturb wzr, [x18, #0x1]
  check 0x7801516a, sturh w10, [x11, #0x15]
  check 0x781f63bc, sturh w28, [x29, #-0xa]
  check 0xc82063f9, stxp w0, x25, x24, [sp]
  check 0x88007d11, stxr w0, w17, [x8]
  check 0x080e7da3, stxrb w14, w3, [x13]
  check 0x081f7c37, stxrb wzr, w23, [x1]
  check 0x48107fe4, stxrh w16, w4, [sp]
  check 0xd9e027ff, stz2g sp, [sp], #32
  check 0xd9ef996d, stz2g x13, [x11, #0xf90]
  check 0xd9eba774, stz2g x20, [x27], #0xba0
  check 0xd965dbf6, stzg x22, [sp, #0x5d0]
  check 0xd9685f5c, stzg x28, [x26, #0x850]!
  check 0xd9200266, stzgm x6, [x19]
  check 0x4b35e30e, sub w14, w24, w21, sxtx
  check 0x91001020, sub x0, x1, #-4
  check 0xcb0da4df, sub xzr, x6, x13, lsl #41
  check 0xd1b10b9f, subg sp, x28, #0x310, #0x2
  check 0xd18e3c9f, subg sp, x4, #0xe0, #0xf
  check 0x9ad60214, subp x20, x16, x22
  check 0x9adf0346, subp x6, x26, sp
  check 0xbad700f3, subps x19, x7, x23
  check 0xbac003e7, subps x7, sp, x0
  check 0x6b3ae14a, subs w10, w10, w26, sxtx
  check 0xeb00b306, subs x6, x24, x0, lsl #44
  check 0xd40609a1, svc #0x304d
  check 0xd41f4be1, svc #0xfa5f
  check 0xf82980ef, swp x9, x15, [x7]
  check 0xf83f8377, swp xzr, x23, [x27]
  check 0xb8a0823d, swpa w0, w29, [x17]
  check 0xf8bf803a, swpa xzr, x26, [x1]
  check 0x38a0834b, swpab w0, w11, [x26]
  check 0x38ae8324, swpab w14, w4, [x25]
  check 0x78ad8081, swpah w13, w1, [x4]
  check 0x78bf8088, swpah wzr, w8, [x4]
  check 0xb8e082c6, swpal w0, w6, [x22]
  check 0xb8e58301, swpal w5, w1, [x24]
  check 0x38f98010, swpalb w25, w16, [x0]
  check 0x38e58380, swpalb w5, w0, [x28]
  check 0x78ef8094, swpalh w15, w20, [x4]
  check 0x78e78237, swpalh w7, w23, [x17]
  check 0x382c80fc, swpb w12, w28, [x7]
  check 0x382383e2, swpb w3, w2, [sp]
  check 0x783f8038, swph wzr, w24, [x1]
  check 0x783f80f9, swph wzr, w25, [x7]
  check 0xb865803d, swpl w5, w29, [x1]
  check 0xf87c838f, swpl x28, x15, [x28]
  check 0x387f8293, swplb wzr, w19, [x20]
  check 0x387f83f6, swplb wzr, w22, [sp]
  check 0x786681db, swplh w6, w27, [x14]
  check 0x787f8188, swplh wzr, w8, [x12]
  check 0x19218040, swpp x0, x1, [x2]
  check 0x1938822b, swpp x11, x24, [x17]
  check 0x19a18040, swppa x0, x1, [x2]
  check 0x19a381cb, swppa x11, x3, [x14]
  check 0x19e18040, swppal x0, x1, [x2]
  check 0x19fc82f0, swppal x16, x28, [x23]
  check 0x19618040, swppl x0, x1, [x2]
  check 0x197882e5, swppl x5, x24, [x23]
  check 0x13001c00, sxtb w0, w0
  check 0x93401c00, sxtb x0, w0
  check 0x13003c00, sxth w0, w0
  check 0x13003ceb, sxth w11, w7
  check 0x93403c00, sxth x0, w0
  check 0x93407c00, sxtw x0, w0
  check 0x93407f8c, sxtw x12, w28
  check 0x93407dc5, sxtw x5, w14
  check 0xd5087100, sys #0, c7, c1, #0, x0
  check 0xd508cfc2, sys #0x0, c12, c15, #0x6, x2
  check 0xd50fed3f, sys #0x7, c14, c13, #0x1
  check 0xd50b7420, sys #3, c7, c4, #1, x0
  check 0xd52b7420, sysl x0, #3, c7, c4, #1
  check 0xd52b4b5c, sysl x28, #0x3, c4, c11, #0x2
  check 0xd52a36df, sysl xzr, #0x2, c3, c6, #0x6
  check 0xd50c979f, tlbi alle1nxs
  check 0xd50c90bd, tlbi ipas2le1isnxs, x29
  check 0xd50c80df, tlbi ripas2le1is, xzr
  check 0xd50896ff, tlbi rvaale1nxs, xzr
  check 0xd5088635, tlbi rvae1, x21
  check 0xd50882bf, tlbi rvale1is, xzr
  check 0xd5089320, tlbi vae1isnxs, x0
  check 0xd508831f, tlbi vmalle1is
  check 0xd503225f, tsb csync
  check 0x6a52041f, tst w0, w18, lsr #1
  check 0xeac10c1f, tst x0, x1, ror #3
  check 0xead01abf, tst x21, x16, ror #6
  check 0xd373751a, ubfiz x26, x8, #13, #30
  check 0xd3603849, ubfiz x9, x2, #32, #15
  check 0x530266ca, ubfx w10, w22, #2, #24
  check 0x53196970, ubfx w16, w11, #25, #2
  check 0x00000000, udf #0
  check 0x0000ffff, udf #65535
  check 0x1ac00800, udiv w0, w0, w0
  check 0x1ac809ff, udiv wzr, w15, w8
  check 0x9ac008bb, udiv x27, x5, x0
  check 0x9ba00000, umaddl x0, w0, w0, x0
  check 0x9bad3bf4, umaddl x20, wzr, w13, x14
  check 0x9ba36ffb, umaddl x27, wzr, w3, x27
  check 0x11c40000, umax w0, w0, #0
  check 0x1ac06400, umax w0, w0, w0
  check 0x91c7fc20, umax x0, x1, #255
  check 0x9adf669b, umax x27, x20, xzr
  check 0x91c51827, umax x7, x1, #0x46
  check 0x11cc0000, umin w0, w0, #0
  check 0x1ac06c00, umin w0, w0, w0
  check 0x11cdd004, umin w4, w0, #0x74
  check 0x91cff83d, umin x29, x1, #0xfe
  check 0x9ba0fc00, umnegl x0, w0, w0
  check 0x9bbbfffe, umnegl x30, wzr, w27
  check 0x9bacfec9, umnegl x9, w22, w12
  check 0x9ba08000, umsubl x0, w0, w0, x0
  check 0x9bbf8a6e, umsubl x14, w19, wzr, x2
  check 0x9ba080c9, umsubl x9, w6, w0, x0
  check 0x9bc07c00, umulh x0, x0, x0
  check 0x9bc87c9f, umulh xzr, x4, x8
  check 0x9bc37d1f, umulh xzr, x8, x3
  check 0x9ba07c00, umull x0, w0, w0
  check 0x9bb27c8d, umull x13, w4, w18
  check 0x9bae7ff7, umull x23, wzr, w14
  check 0x53001c00, uxtb w0, w0
  check 0x53001f22, uxtb w2, w25
  check 0x53003c00, uxth w0, w0
  check 0x53003d8c, uxth w12, w12
  check 0x53003c7b, uxth w27, w3
  check 0xd5031000, wfet x0
  check 0xd5031020, wfit x0
  check 0xd500403f, xaflag
  check 0xdac147e0, xpacd x0
  check 0xdac143e0, xpaci x0
  check 0xd50320ff, xpaclri

.globl assembled_end
assembled_end:
.section .note.GNU-stack, "", %progbits
