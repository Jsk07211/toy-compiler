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
    addi sp, sp, -80
    jal zero, foo_entry
foo_entry:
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
    # $call print_num(x)
    sd a0, 0(sp)
    sd a1, 8(sp)
    addi a0, a0, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    # $call print_num(y)
    sd a0, 0(sp)
    sd a1, 8(sp)
    addi a0, a1, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    # _tmp1 = $alloc_single s
    li t0, 16
    sd a0, 0(sp)
    sd a1, 8(sp)
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -32(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    li t0, 12
    ld t4, -32(fp)
    sd t0, 0(t4)
    ld t4, -32(fp)
    addi t4, t4, 8
    sd t4, -32(fp)
    # p = $copy _tmp1
    ld t4, -32(fp)
    addi t4, t4, 0
    sd t4, -56(fp)
    # _inner2 = $gfp p s::f1
    ld t4, -56(fp)
    addi t1, t4, 0
    addi t4, t1, 0
    sd t4, -24(fp)
    # $store _inner2 x
    ld t4, -24(fp)
    sd a0, 0(t4)
    # _tmp3 = $arith add x y
    add t4, a0, a1
    sd t4, -40(fp)
    # _inner2 = $gfp p s::f2
    ld t4, -56(fp)
    addi t1, t4, 0
    addi t4, t1, 8
    sd t4, -24(fp)
    # $store _inner2 _tmp3
    ld t4, -24(fp)
    ld t5, -40(fp)
    sd t5, 0(t4)
    # _tmp3 = $arith add x y
    add t4, a0, a1
    sd t4, -40(fp)
    # _tmp4 = $arith add _tmp3 y
    ld t4, -40(fp)
    add t4, t4, a1
    sd t4, -48(fp)
    # _inner2 = $gfp p s::f3
    ld t4, -56(fp)
    addi t1, t4, 0
    addi t4, t1, 16
    sd t4, -24(fp)
    # $store _inner2 _tmp4
    ld t4, -24(fp)
    ld t5, -48(fp)
    sd t5, 0(t4)
    ld t4, -56(fp)
    addi a0, t4, 0
    jal zero, foo_epilogue

foo_epilogue:

    addi sp, sp, 80
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl main
main:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -80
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
    # _const_0 = $const 0
    addi t4, zero, 0
    sd t4, -24(fp)
    # _const_2 = $const 2
    li t4, 2
    sd t4, -32(fp)
    # _const_3 = $const 3
    li t4, 3
    sd t4, -40(fp)
    # _tmp1 = $alloc_single s
    li t0, 16
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -56(fp)
    li t0, 12
    ld t4, -56(fp)
    sd t0, 0(t4)
    ld t4, -56(fp)
    addi t4, t4, 8
    sd t4, -56(fp)
    # p = $copy _tmp1
    ld t4, -56(fp)
    addi t4, t4, 0
    sd t4, -72(fp)
    # _tmp1 = $call foo(_const_3, _const_2)
    ld t4, -40(fp)
    addi a0, t4, 0
    ld t4, -32(fp)
    addi a1, t4, 0
    jal ra, foo
    addi t4, a0, 0
    sd t4, -56(fp)
    # p = $copy _tmp1
    ld t4, -56(fp)
    addi t4, t4, 0
    sd t4, -72(fp)
    # _inner2 = $gfp p s::f1
    ld t4, -72(fp)
    addi t1, t4, 0
    addi t4, t1, 0
    sd t4, -48(fp)
    # _tmp3 = $load _inner2
    ld t4, -48(fp)
    ld t5, 0(t4)
    sd t5, -64(fp)
    # $call print_num(_tmp3)
    ld t4, -64(fp)
    addi a0, t4, 0
    jal ra, print_num
    # _inner2 = $gfp p s::f2
    ld t4, -72(fp)
    addi t1, t4, 0
    addi t4, t1, 8
    sd t4, -48(fp)
    # _tmp3 = $load _inner2
    ld t4, -48(fp)
    ld t5, 0(t4)
    sd t5, -64(fp)
    # $call print_num(_tmp3)
    ld t4, -64(fp)
    addi a0, t4, 0
    jal ra, print_num
    # _inner2 = $gfp p s::f3
    ld t4, -72(fp)
    addi t1, t4, 0
    addi t4, t1, 16
    sd t4, -48(fp)
    # _tmp3 = $load _inner2
    ld t4, -48(fp)
    ld t5, 0(t4)
    sd t5, -64(fp)
    # $call print_num(_tmp3)
    ld t4, -64(fp)
    addi a0, t4, 0
    jal ra, print_num
    ld t4, -24(fp)
    addi a0, t4, 0
    jal zero, main_epilogue

main_epilogue:

    addi sp, sp, 80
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


