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
    addi sp, sp, -48
    jal zero, main_entry
main_entry:
    addi t4, zero, 0
    sd t4, -24(fp)
    addi t4, zero, 0
    sd t4, -32(fp)
    addi t4, zero, 0
    sd t4, -40(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -24(fp)
    # $call print_num(_const_1)
    # "print_num"
    ld t4, -24(fp)
    addi a0, t4, 0
    jal ra, print_num
    # _tmp1 = $alloc_single int
    addi a0, zero, 16
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -32(fp)
    # Get header
    li t0, 4
    # store header -> lhs
    ld t4, -32(fp)
    sd t0, 0(t4)
    # Point to start of first elem
    ld t4, -32(fp)
    addi t4, t4, 8
    sd t4, -32(fp)
    addi t4, zero, 0
    sd t4, -32(fp)
    # x = $copy _tmp1
    ld t4, -32(fp)
    addi t4, t4, 0
    sd t4, -40(fp)
    # $call print_num(x)
    # "print_num"
    ld t4, -40(fp)
    addi a0, t4, 0
    jal ra, print_num
    # _tmp1 = $load x
    ld t4, -40(fp)
    addi t4, t4, 0
    sd t4, -32(fp)
    ld t4, -32(fp)
    addi a0, t4, 0
    jal zero, main_epilogue

main_epilogue:

    addi sp, sp, 48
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


