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
    addi sp, sp, -112
    jal zero, foo_entry
foo_entry:
    # local "_const_10" dst Virtual(0)
    addi t4, zero, 0
    sd t4, -24(fp)
    # local "_tmp1" dst Virtual(1)
    addi t4, zero, 0
    sd t4, -32(fp)
    # local "_tmp2" dst Virtual(2)
    addi t4, zero, 0
    sd t4, -40(fp)
    # _const_10 = $const 10
    li t4, 10
    sd t4, -24(fp)
    # $call print_num(a)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    sd a3, 24(sp)
    sd a4, 32(sp)
    sd a5, 40(sp)
    sd a6, 48(sp)
    sd a7, 56(sp)
    addi a0, a0, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld a3, 24(sp)
    ld a4, 32(sp)
    ld a5, 40(sp)
    ld a6, 48(sp)
    ld a7, 56(sp)
    # _tmp1 = $arith mul a _const_10
    ld t5, -24(fp)
    mul t4, a0, t5
    sd t4, -32(fp)
    # _tmp2 = $arith add _tmp1 b
    ld t4, -32(fp)
    add t4, t4, a1
    sd t4, -40(fp)
    # a = $copy _tmp2
    ld t4, -40(fp)
    addi a0, t4, 0
    # _tmp2 = $arith mul a _const_10
    ld t5, -24(fp)
    mul t4, a0, t5
    sd t4, -40(fp)
    # _tmp1 = $arith add _tmp2 c
    ld t4, -40(fp)
    add t4, t4, a2
    sd t4, -32(fp)
    # a = $copy _tmp1
    ld t4, -32(fp)
    addi a0, t4, 0
    # _tmp1 = $arith mul a _const_10
    ld t5, -24(fp)
    mul t4, a0, t5
    sd t4, -32(fp)
    # _tmp2 = $arith add _tmp1 d
    ld t4, -32(fp)
    add t4, t4, a3
    sd t4, -40(fp)
    # a = $copy _tmp2
    ld t4, -40(fp)
    addi a0, t4, 0
    # _tmp2 = $arith mul a _const_10
    ld t5, -24(fp)
    mul t4, a0, t5
    sd t4, -40(fp)
    # _tmp1 = $arith add _tmp2 e
    ld t4, -40(fp)
    add t4, t4, a4
    sd t4, -32(fp)
    # a = $copy _tmp1
    ld t4, -32(fp)
    addi a0, t4, 0
    # _tmp1 = $arith mul a _const_10
    ld t5, -24(fp)
    mul t4, a0, t5
    sd t4, -32(fp)
    # _tmp2 = $arith add _tmp1 f
    ld t4, -32(fp)
    add t4, t4, a5
    sd t4, -40(fp)
    # a = $copy _tmp2
    ld t4, -40(fp)
    addi a0, t4, 0
    # _tmp2 = $arith mul a _const_10
    ld t5, -24(fp)
    mul t4, a0, t5
    sd t4, -40(fp)
    # _tmp1 = $arith add _tmp2 g
    ld t4, -40(fp)
    add t4, t4, a6
    sd t4, -32(fp)
    # a = $copy _tmp1
    ld t4, -32(fp)
    addi a0, t4, 0
    # _tmp1 = $arith mul a _const_10
    ld t5, -24(fp)
    mul t4, a0, t5
    sd t4, -32(fp)
    # _tmp2 = $arith add _tmp1 h
    ld t4, -32(fp)
    add t4, t4, a7
    sd t4, -40(fp)
    # a = $copy _tmp2
    ld t4, -40(fp)
    addi a0, t4, 0
    # _tmp2 = $arith add a i
    ld t1, 0(fp)
    add t4, a0, t1
    sd t4, -40(fp)
    # a = $copy _tmp2
    ld t4, -40(fp)
    addi a0, t4, 0
    # _tmp2 = $arith mul _const_10 j
    ld t1, 8(fp)
    ld t4, -24(fp)
    mul t4, t4, t1
    sd t4, -40(fp)
    # _tmp1 = $arith add a _tmp2
    ld t5, -40(fp)
    add t4, a0, t5
    sd t4, -32(fp)
    # a = $copy _tmp1
    ld t4, -32(fp)
    addi a0, t4, 0
    # $call print_num(b)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    sd a3, 24(sp)
    sd a4, 32(sp)
    sd a5, 40(sp)
    sd a6, 48(sp)
    sd a7, 56(sp)
    addi a0, a1, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld a3, 24(sp)
    ld a4, 32(sp)
    ld a5, 40(sp)
    ld a6, 48(sp)
    ld a7, 56(sp)
    # $call print_num(c)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    sd a3, 24(sp)
    sd a4, 32(sp)
    sd a5, 40(sp)
    sd a6, 48(sp)
    sd a7, 56(sp)
    addi a0, a2, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld a3, 24(sp)
    ld a4, 32(sp)
    ld a5, 40(sp)
    ld a6, 48(sp)
    ld a7, 56(sp)
    # $call print_num(d)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    sd a3, 24(sp)
    sd a4, 32(sp)
    sd a5, 40(sp)
    sd a6, 48(sp)
    sd a7, 56(sp)
    addi a0, a3, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld a3, 24(sp)
    ld a4, 32(sp)
    ld a5, 40(sp)
    ld a6, 48(sp)
    ld a7, 56(sp)
    # $call print_num(e)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    sd a3, 24(sp)
    sd a4, 32(sp)
    sd a5, 40(sp)
    sd a6, 48(sp)
    sd a7, 56(sp)
    addi a0, a4, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld a3, 24(sp)
    ld a4, 32(sp)
    ld a5, 40(sp)
    ld a6, 48(sp)
    ld a7, 56(sp)
    # $call print_num(f)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    sd a3, 24(sp)
    sd a4, 32(sp)
    sd a5, 40(sp)
    sd a6, 48(sp)
    sd a7, 56(sp)
    addi a0, a5, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld a3, 24(sp)
    ld a4, 32(sp)
    ld a5, 40(sp)
    ld a6, 48(sp)
    ld a7, 56(sp)
    # $call print_num(g)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    sd a3, 24(sp)
    sd a4, 32(sp)
    sd a5, 40(sp)
    sd a6, 48(sp)
    sd a7, 56(sp)
    addi a0, a6, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld a3, 24(sp)
    ld a4, 32(sp)
    ld a5, 40(sp)
    ld a6, 48(sp)
    ld a7, 56(sp)
    # $call print_num(h)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    sd a3, 24(sp)
    sd a4, 32(sp)
    sd a5, 40(sp)
    sd a6, 48(sp)
    sd a7, 56(sp)
    addi a0, a7, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld a3, 24(sp)
    ld a4, 32(sp)
    ld a5, 40(sp)
    ld a6, 48(sp)
    ld a7, 56(sp)
    # $call print_num(i)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    sd a3, 24(sp)
    sd a4, 32(sp)
    sd a5, 40(sp)
    sd a6, 48(sp)
    sd a7, 56(sp)
    ld a0, 0(fp)
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld a3, 24(sp)
    ld a4, 32(sp)
    ld a5, 40(sp)
    ld a6, 48(sp)
    ld a7, 56(sp)
    # $call print_num(j)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    sd a3, 24(sp)
    sd a4, 32(sp)
    sd a5, 40(sp)
    sd a6, 48(sp)
    sd a7, 56(sp)
    ld a0, 8(fp)
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld a3, 24(sp)
    ld a4, 32(sp)
    ld a5, 40(sp)
    ld a6, 48(sp)
    ld a7, 56(sp)
    addi a0, a0, 0
    jal zero, foo_epilogue

foo_epilogue:

    addi sp, sp, 112
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl main
main:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -144
    jal zero, main_entry
main_entry:
    # local "_const_1" dst Virtual(0)
    addi t4, zero, 0
    sd t4, -24(fp)
    # local "_const_107" dst Virtual(1)
    addi t4, zero, 0
    sd t4, -32(fp)
    # local "_const_2" dst Virtual(2)
    addi t4, zero, 0
    sd t4, -40(fp)
    # local "_const_3" dst Virtual(3)
    addi t4, zero, 0
    sd t4, -48(fp)
    # local "_const_4" dst Virtual(4)
    addi t4, zero, 0
    sd t4, -56(fp)
    # local "_const_5" dst Virtual(5)
    addi t4, zero, 0
    sd t4, -64(fp)
    # local "_const_6" dst Virtual(6)
    addi t4, zero, 0
    sd t4, -72(fp)
    # local "_const_7" dst Virtual(7)
    addi t4, zero, 0
    sd t4, -80(fp)
    # local "_const_8" dst Virtual(8)
    addi t4, zero, 0
    sd t4, -88(fp)
    # local "_tmp1" dst Virtual(9)
    addi t4, zero, 0
    sd t4, -96(fp)
    # local "_tmp2" dst Virtual(10)
    addi t4, zero, 0
    sd t4, -104(fp)
    # local "_tmp3" dst Virtual(11)
    addi t4, zero, 0
    sd t4, -112(fp)
    # local "x" dst Virtual(12)
    addi t4, zero, 0
    sd t4, -120(fp)
    # _const_0 = $const 0
    # _const_1 = $const 1
    li t4, 1
    sd t4, -24(fp)
    # _const_107 = $const 107
    li t4, 107
    sd t4, -32(fp)
    # _const_2 = $const 2
    li t4, 2
    sd t4, -40(fp)
    # _const_3 = $const 3
    li t4, 3
    sd t4, -48(fp)
    # _const_4 = $const 4
    li t4, 4
    sd t4, -56(fp)
    # _const_5 = $const 5
    li t4, 5
    sd t4, -64(fp)
    # _const_6 = $const 6
    li t4, 6
    sd t4, -72(fp)
    # _const_7 = $const 7
    li t4, 7
    sd t4, -80(fp)
    # _const_8 = $const 8
    li t4, 8
    sd t4, -88(fp)
    # _tmp1 = $arith sub _const_0 _const_2
    ld t5, -40(fp)
    sub t4, zero, t5
    sd t4, -96(fp)
    # _tmp2 = $call foo(_const_1, _const_3, _const_5, _const_7, _const_2, _const_4, _const_6, _const_8, _const_7, _tmp1)
    ld t4, -24(fp)
    addi a0, t4, 0
    ld t4, -48(fp)
    addi a1, t4, 0
    ld t4, -64(fp)
    addi a2, t4, 0
    ld t4, -80(fp)
    addi a3, t4, 0
    ld t4, -40(fp)
    addi a4, t4, 0
    ld t4, -56(fp)
    addi a5, t4, 0
    ld t4, -72(fp)
    addi a6, t4, 0
    ld t4, -88(fp)
    addi a7, t4, 0
    ld t3, -80(fp)
    sd t3, 0(sp)
    ld t3, -96(fp)
    sd t3, 8(sp)
    jal ra, foo
    addi t4, a0, 0
    sd t4, -104(fp)
    # x = $copy _tmp2
    ld t4, -104(fp)
    addi t4, t4, 0
    sd t4, -120(fp)
    # _tmp2 = $arith div x _const_107
    ld t4, -32(fp)
    seqz t2, t4
    ld t4, -120(fp)
    ld t5, -32(fp)
    div t4, t4, t5
    sd t4, -104(fp)
    ld t4, -104(fp)
    add t4, t4, t2
    sd t4, -104(fp)
    # _tmp3 = $arith mul _tmp2 _const_107
    ld t4, -104(fp)
    ld t5, -32(fp)
    mul t4, t4, t5
    sd t4, -112(fp)
    # _tmp2 = $arith sub x _tmp3
    ld t4, -120(fp)
    ld t5, -112(fp)
    sub t4, t4, t5
    sd t4, -104(fp)
    # x = $copy _tmp2
    ld t4, -104(fp)
    addi t4, t4, 0
    sd t4, -120(fp)
    ld t4, -120(fp)
    addi a0, t4, 0
    jal zero, main_epilogue

main_epilogue:

    addi sp, sp, 144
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


