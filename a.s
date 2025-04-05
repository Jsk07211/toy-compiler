	.section .data
.globl _foo
_foo:
    .quad foo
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
    .globl foo
foo:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -32
    jal zero, foo_entry
foo_entry:
    addi t4, zero, 0
    sd t4, -24(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -24(fp)
    ld t4, -24(fp)
    addi a0, t4, 0
    jal zero, foo_epilogue

foo_epilogue:

    addi sp, sp, 32
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl main
main:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -112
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
    addi t4, zero, 0
    sd t4, -72(fp)
    addi t4, zero, 0
    sd t4, -80(fp)
    addi t4, zero, 0
    sd t4, -88(fp)
    addi t4, zero, 0
    sd t4, -96(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -24(fp)
    # _const_2 = $const 2
    li t4, 2
    sd t4, -32(fp)
    # _const_3 = $const 3
    li t4, 3
    sd t4, -40(fp)
    # _const_4 = $const 4
    li t4, 4
    sd t4, -48(fp)
    # _const_5 = $const 5
    li t4, 5
    sd t4, -56(fp)
    # _const_6 = $const 6
    li t4, 6
    sd t4, -64(fp)
    # _const_7 = $const 7
    li t4, 7
    sd t4, -72(fp)
    # _const_8 = $const 8
    li t4, 8
    sd t4, -80(fp)
    # _const_9 = $const 9
    li t4, 9
    sd t4, -88(fp)
    # _tmp1 = $call foo(_const_1, _const_2, _const_3, _const_4, _const_5, _const_6, _const_7, _const_8, _const_9)
    ld t4, -24(fp)
    addi a0, t4, 0
    ld t4, -32(fp)
    addi a1, t4, 0
    ld t4, -40(fp)
    addi a2, t4, 0
    ld t4, -48(fp)
    addi a3, t4, 0
    ld t4, -56(fp)
    addi a4, t4, 0
    ld t4, -64(fp)
    addi a5, t4, 0
    ld t4, -72(fp)
    addi a6, t4, 0
    ld t4, -80(fp)
    addi a7, t4, 0
    # arg Reg(Virtual(8))
    ld t3, 32(fp)
    sd t3, 0(sp)
    jal ra, foo
    addi t4, a0, 0
    sd t4, -96(fp)
    ld t4, -96(fp)
    addi a0, t4, 0
    jal zero, main_epilogue

main_epilogue:

    addi sp, sp, 112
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


