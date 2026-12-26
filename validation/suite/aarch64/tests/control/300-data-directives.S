.data
.balign 8
.globl values
.type values, %object
values:
.byte 1
.byte 0
.hword 0x1122
.word 0x33445566
.xword 0x1122334455667788
.dword values + 8
.xword end - values
.2byte 2
.short 3
.4byte 4
.8byte 8
end:
.size values, .-values

.text
.globl by_number
.type by_number, %function
by_number:
.inst 0x8b010000, 0x91001400 // add x0, x0, x1; add x0, x0, #5
.inst 0xd65f03c0 // ret
.size by_number, .-by_number
