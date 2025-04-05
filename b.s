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
    # _const_0 = $const 0
    addi t4, zero, 0
    sd t4, -24(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -32(fp)
    # _const_99 = $const 99
    li t4, 99
    sd t4, -40(fp)
    # _tmp1 = $cmp gt _const_1 _const_0
    ld t4, -32(fp)
    ld t5, -24(fp)
    sub t0, t4, t5
    sgtz t0, t0
    addi t4, t0, 0
    sd t4, -48(fp)
    # _tmp2 = $cmp lt _const_1 _const_0
    ld t4, -32(fp)
    ld t5, -24(fp)
    sub t0, t4, t5
    sltz t0, t0
    addi t4, t0, 0
    sd t4, -56(fp)
    # _tmp3 = $cmp eq _tmp2 _const_0
    ld t4, -56(fp)
    ld t5, -24(fp)
    sub t0, t4, t5
    seqz t0, t0
    addi t4, t0, 0
    sd t4, -64(fp)
    # _tmp2 = $arith add _tmp1 _tmp3
    ld t4, -48(fp)
    ld t5, -64(fp)
    add t4, t4, t5
    sd t4, -56(fp)
    # _tmp3 = $cmp eq _const_1 _const_0
    ld t4, -32(fp)
    ld t5, -24(fp)
    sub t0, t4, t5
    seqz t0, t0
    addi t4, t0, 0
    sd t4, -64(fp)
    # _tmp1 = $cmp eq _tmp3 _const_0
    ld t4, -64(fp)
    ld t5, -24(fp)
    sub t0, t4, t5
    seqz t0, t0
    addi t4, t0, 0
    sd t4, -48(fp)
    # _tmp3 = $arith add _tmp2 _tmp1
    ld t4, -56(fp)
    ld t5, -48(fp)
    add t4, t4, t5
    sd t4, -64(fp)
    # _tmp1 = $cmp ne _const_1 _const_0
    ld t4, -32(fp)
    ld t5, -24(fp)
    sub t0, t4, t5
    snez t0, t0
    addi t4, t0, 0
    sd t4, -48(fp)
    # _tmp2 = $arith add _tmp3 _tmp1
    ld t4, -64(fp)
    ld t5, -48(fp)
    add t4, t4, t5
    sd t4, -56(fp)
    # _tmp1 = $cmp gte _const_1 _const_0
    ld t4, -32(fp)
    ld t5, -24(fp)
    sub t0, t4, t5
    sltz t0, t0
    seqz t0, t0
    addi t4, t0, 0
    sd t4, -48(fp)
    # _tmp3 = $arith add _tmp2 _tmp1
    ld t4, -56(fp)
    ld t5, -48(fp)
    add t4, t4, t5
    sd t4, -64(fp)
    # _tmp1 = $cmp lte _const_1 _const_0
    ld t4, -32(fp)
    ld t5, -24(fp)
    sub t0, t4, t5
    sgtz t0, t0
    seqz t0, t0
    addi t4, t0, 0
    sd t4, -48(fp)
    # _tmp2 = $cmp eq _tmp1 _const_0
    ld t4, -48(fp)
    ld t5, -24(fp)
    sub t0, t4, t5
    seqz t0, t0
    addi t4, t0, 0
    sd t4, -56(fp)
    # _tmp1 = $arith add _tmp3 _tmp2
    ld t4, -64(fp)
    ld t5, -56(fp)
    add t4, t4, t5
    sd t4, -48(fp)
    # _tmp2 = $cmp eq _const_99 _const_0
    ld t4, -40(fp)
    ld t5, -24(fp)
    sub t0, t4, t5
    seqz t0, t0
    addi t4, t0, 0
    sd t4, -56(fp)
    # _tmp3 = $arith add _tmp1 _tmp2
    ld t4, -48(fp)
    ld t5, -56(fp)
    add t4, t4, t5
    sd t4, -64(fp)
    ld t4, -64(fp)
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

