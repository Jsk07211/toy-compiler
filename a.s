	.section .data
.globl _bar
_bar:
    .quad bar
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
    .globl bar
bar:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -32
    sd a0, 8(sp)
    sd a1, 16(sp)
    jal zero, bar_entry
bar_entry:
    addi t4, zero, 0
    sd t4, -24(fp)
    addi a0, zero, 0
    addi a1, zero, 0
    # _tmp1 = $arith mul x y
    mul t4, a0, a1
    sd t4, -24(fp)
    ld t4, -24(fp)
    addi a0, t4, 0
    jal zero, bar_epilogue

bar_epilogue:
    ld a0, 8(sp)
    ld a1, 16(sp)

    addi sp, sp, 32
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl foo
foo:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -32
    sd a0, 8(sp)
    sd a1, 16(sp)
    jal zero, foo_entry
foo_entry:
    addi t4, zero, 0
    sd t4, -24(fp)
    addi a0, zero, 0
    addi a1, zero, 0
    # _tmp1 = $arith sub x y
    sub t4, a0, a1
    sd t4, -24(fp)
    ld t4, -24(fp)
    addi a0, t4, 0
    jal zero, foo_epilogue

foo_epilogue:
    ld a0, 8(sp)
    ld a1, 16(sp)

    addi sp, sp, 32
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl main
main:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -102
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
    # _const_10 = $const 10
    li t4, 10
    sd t4, -24(fp)
    # _const_4 = $const 4
    li t4, 4
    sd t4, -32(fp)
    # _const_5 = $const 5
    li t4, 5
    sd t4, -40(fp)
    # _const_7 = $const 7
    li t4, 7
    sd t4, -48(fp)
    # _tmp1 = $call foo(_const_10, _const_7)
    ld t4, -24(fp)
    addi a0, t4, 0
    ld t4, -48(fp)
    addi a1, t4, 0
    addi t4, a0, 0
    sd t4, -56(fp)
    # _tmp2 = $call bar(_const_5, _const_4)
    ld t4, -40(fp)
    addi a0, t4, 0
    ld t4, -32(fp)
    addi a1, t4, 0
    addi t4, a0, 0
    sd t4, -64(fp)
    # _tmp3 = $arith add _tmp1 _tmp2
    ld t4, -56(fp)
    ld t5, -64(fp)
    add t4, t4, t5
    sd t4, -72(fp)
    ld t4, -72(fp)
    addi a0, t4, 0
    jal zero, main_epilogue

main_epilogue:

    addi sp, sp, 102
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


