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
    addi sp, sp, -96
    jal zero, main_entry
main_entry:
    addi t4, zero, 0
    sd t4, -48(fp)
    addi t4, zero, 0
    sd t4, -56(fp)
    addi t4, zero, 0
    sd t4, -64(fp)
    sd zero, -32(fp)
    addi t4, zero, 0
    sd t4, -72(fp)
    sd zero, -40(fp)
    li t3, 2
    sd t3, -24(fp)
    jal ra, _cflat_init_gc
    # _const_5 = $const 5
    li t4, 5
    sd t4, -48(fp)
    # _const_9 = $const 9
    li t4, 9
    sd t4, -56(fp)
    # _tmp1 = $alloc_array _const_5 int
    ld t4, -48(fp)
    ble t4, zero, .invalid_array_length
    li t0, 2305843009213693952
    ld t4, -48(fp)
    bge t4, t0, .invalid_array_length
    ld t4, -48(fp)
    addi t0, t4, 1
    addi a0, t0, 0
    jal ra, _cflat_alloc
    sd a0, -32(fp)
    ld t5, -32(fp)
    sd t5, -80(fp)
    ld t4, -48(fp)
    slli t0, t4, 3
    addi t0, t0, 2
    ld t4, -80(fp)
    sd t0, 0(t4)
    ld t0, -32(fp)
    addi t0, t0, 8
    sd t0, -32(fp)
    # x = $copy _tmp1
    ld t3, -32(fp)
    sd t3, -40(fp)
    # _inner2 = $gep x _const_9 [true]
    ld t5, -40(fp)
    sd t5, -88(fp)
    ld t4, -88(fp)
    ld t0, -8(t4)
    srli t0, t0, 3
    addi a7, t0, 0
    ld t4, -56(fp)
    addi a6, t4, 0
    ld t5, -56(fp)
    ble t0, t5, .out_of_bounds
    addi t0, zero, 0
    ld t4, -56(fp)
    blt t4, zero, .out_of_bounds
    ld t4, -56(fp)
    slli t0, t4, 3
    ld t1, -40(fp)
    add t0, t1, t0
    addi t4, t0, 0
    sd t4, -64(fp)
    # _tmp3 = $load _inner2
    ld t4, -64(fp)
    ld t5, 0(t4)
    sd t5, -72(fp)
    ld t4, -72(fp)
    addi a0, t4, 0
    jal zero, main_epilogue

main_epilogue:

    addi sp, sp, 96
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


