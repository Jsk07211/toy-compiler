	.section .data
.globl _main
_main:
    .quad main
	.section .rodata

out_of_bounds_msg:
    .asciz "out-of-bounds array access"
invalid_array_length_msg:
    .asciz "invalid allocation amount"


	.text
	.section .text
    .globl main
main:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -64
    jal zero, main_entry
main_entry:
    addi t4, zero, 0
    sd t4, -24(fp)
    addi t4, zero, 0
    sd t4, -32(fp)
    addi t4, zero, 0
    sd t4, -40(fp)
    addi t4, zero, 0
    sd t4, -48(fp)
    addi t4, zero, 0
    sd t4, -56(fp)
    addi t4, zero, 0
    sd t4, -64(fp)
    # _const_3 = $const 3
    li t4, 3
    sd t4, -24(fp)
    # _const_5 = $const 5
    li t4, 5
    sd t4, -32(fp)
    # _tmp1 = $alloc_array _const_5 int
    ld t4, -32(fp)
    ble t4, zero, .invalid_array_length
    li t0, 2305843009213693952
    ld t4, -32(fp)
    bge t4, t0, .invalid_array_length
    ld t4, -32(fp)
    slli t4, t4, 3
    sd t4, -32(fp)
    ld t4, -32(fp)
    addi t0, t4, 8
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -48(fp)
    ld t4, -32(fp)
    or t3, t4, t3
    li t0, 2
    ld t4, -48(fp)
    sd t0, 0(t4)
    ld t4, -48(fp)
    addi t4, t4, 8
    sd t4, -48(fp)
    # x = $copy _tmp1
    ld t4, -48(fp)
    addi t4, t4, 0
    sd t4, -64(fp)
    # _inner2 = $gep x _const_3 [true]
    ld t4, -64(fp)
    ld t0, -8(t4)
    srli t0, t0, 3
    blt t3, zero, .out_of_bounds
    bge t3, t0, .out_of_bounds
    ld t4, -24(fp)
    slli t4, t4, 3
    sd t4, -24(fp)
    ld t4, -64(fp)
    ld t5, -24(fp)
    add t4, t4, t5
    sd t4, -40(fp)
    # _tmp3 = $load _inner2
    ld t4, -40(fp)
    ld t5, 0(t4)
    sd t5, -56(fp)
    ld t4, -56(fp)
    addi a0, t4, 0
    jal zero, main_epilogue

main_epilogue:

    addi sp, sp, 64
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra


    .text
    .align 8
.out_of_bounds:
    la a0, out_of_bounds_msg
    call _cflat_panic
.invalid_array_length:
    la a0, invalid_array_length_msg
    call _cflat_panic


