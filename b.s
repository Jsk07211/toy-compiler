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
    # _tmp1 = $alloc_single int
    li t0, 16
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -24(fp)
    li t0, 4
    ld t4, -24(fp)
    sd t0, 0(t4)
    ld t4, -24(fp)
    addi t4, t4, 8
    sd t4, -24(fp)
    # x = $copy _tmp1
    ld t4, -24(fp)
    addi t4, t4, 0
    sd t4, -40(fp)
    # _tmp2 = $load x
    ld t4, -40(fp)
    ld t5, 0(t4)
    sd t5, -32(fp)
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