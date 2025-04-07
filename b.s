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
    # Local "_const_1" : Virtual(0)
    addi t4, zero, 0
    sd t4, -24(fp)
    # Local "_inner2" : Virtual(1)
    addi t4, zero, 0
    sd t4, -32(fp)
    # Local "_tmp1" : Virtual(2)
    addi t4, zero, 0
    sd t4, -40(fp)
    # Local "_tmp3" : Virtual(3)
    addi t4, zero, 0
    sd t4, -48(fp)
    # Local "x" : Virtual(4)
    addi t4, zero, 0
    sd t4, -56(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -24(fp)
    # $call print_num(_const_1)
    ld t4, -24(fp)
    addi a0, t4, 0
    jal ra, print_num
    # _tmp1 = $alloc_single foo
    li t0, 16
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -40(fp)
    li t0, 8
    ld t4, -40(fp)
    sd t0, 0(t4)
    ld t4, -40(fp)
    addi t4, t4, 8
    sd t4, -40(fp)
    # x = $copy _tmp1
    ld t4, -40(fp)
    addi t4, t4, 0
    sd t4, -56(fp)
    # _inner2 = $gfp x foo::a
    ld t4, -56(fp)
    addi t1, t4, 0
    addi t4, t1, 0
    sd t4, -32(fp)
    # _tmp3 = $load _inner2
    ld t4, -32(fp)
    ld t5, 0(t4)
    sd t5, -48(fp)
    # $call print_num(_tmp3)
    ld t4, -48(fp)
    addi a0, t4, 0
    jal ra, print_num
    # _inner2 = $gfp x foo::b
    ld t4, -56(fp)
    addi t1, t4, 0
    addi t4, t1, 8
    sd t4, -32(fp)
    # $store _inner2 _const_1
    ld t4, -32(fp)
    ld t5, -24(fp)
    sd t5, 0(t4)
    # _inner2 = $gfp x foo::b
    ld t4, -56(fp)
    addi t1, t4, 0
    addi t4, t1, 8
    sd t4, -32(fp)
    # _tmp3 = $load _inner2
    ld t4, -32(fp)
    ld t5, 0(t4)
    sd t5, -48(fp)
    # $call print_num(_tmp3)
    ld t4, -48(fp)
    addi a0, t4, 0
    jal ra, print_num
    # _inner2 = $gfp x foo::b
    ld t4, -56(fp)
    addi t1, t4, 0
    addi t4, t1, 8
    sd t4, -32(fp)
    # _tmp3 = $load _inner2
    ld t4, -32(fp)
    ld t5, 0(t4)
    sd t5, -48(fp)
    ld t4, -48(fp)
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


