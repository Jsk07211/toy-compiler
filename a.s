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
    addi sp, sp, -80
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
    # Local "_tmp4" : Virtual(4)
    addi t4, zero, 0
    sd t4, -56(fp)
    # Local "_tmp5" : Virtual(5)
    addi t4, zero, 0
    sd t4, -64(fp)
    # Local "x" : Virtual(6)
    addi t4, zero, 0
    sd t4, -72(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -24(fp)
    # _tmp1 = $alloc_single foo
    addi a0, zero, 16
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -40(fp)
    # Get header
    li t0, 8
    # store header -> lhs
    ld t4, -40(fp)
    sd t0, 0(t4)
    # Point to start of first elem
    ld t4, -40(fp)
    addi t4, t4, 8
    sd t4, -40(fp)
    addi t4, zero, 0
    sd t4, -40(fp)
    # x = $copy _tmp1
    ld t4, -40(fp)
    addi t4, t4, 0
    sd t4, -72(fp)
    # _inner2 = $gfp x foo::c
    # offset: 16
    # ptr: Reg(Virtual(6))
    ld t4, -72(fp)
    addi t4, t4, 16
    sd t4, -32(fp)
    # _tmp3 = $load _inner2
    ld t4, -32(fp)
    addi t4, t4, 0
    sd t4, -48(fp)
    # $call print_num(_tmp3)
    # "print_num"
    ld t4, -48(fp)
    addi a0, t4, 0
    jal ra, print_num
    # _inner2 = $gfp x foo::b
    # offset: 8
    # ptr: Reg(Virtual(6))
    ld t4, -72(fp)
    addi t4, t4, 8
    sd t4, -32(fp)
    # $store _inner2 _const_1
    ld t4, -24(fp)
    addi t4, t4, 0
    sd t4, -32(fp)
    # _inner2 = $gfp x foo::b
    # offset: 8
    # ptr: Reg(Virtual(6))
    ld t4, -72(fp)
    addi t4, t4, 8
    sd t4, -32(fp)
    # _tmp4 = $load _inner2
    ld t4, -32(fp)
    addi t4, t4, 0
    sd t4, -56(fp)
    # $call print_num(_tmp4)
    # "print_num"
    ld t4, -56(fp)
    addi a0, t4, 0
    jal ra, print_num
    # _inner2 = $gfp x foo::b
    # offset: 8
    # ptr: Reg(Virtual(6))
    ld t4, -72(fp)
    addi t4, t4, 8
    sd t4, -32(fp)
    # _tmp5 = $load _inner2
    ld t4, -32(fp)
    addi t4, t4, 0
    sd t4, -64(fp)
    ld t4, -64(fp)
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


