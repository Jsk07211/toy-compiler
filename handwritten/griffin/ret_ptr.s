	.section .data
.globl _bar
_bar:
    .quad bar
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
    addi sp, sp, -48
    jal zero, bar_entry
bar_entry:
    sd zero, -32(fp)
    sd zero, -40(fp)
    li t3, 2
    sd t3, -24(fp)
    # _tmp1 = $alloc_single int
    li t0, 2
    addi a0, t0, 0
    jal ra, _cflat_alloc
    sd a0, -32(fp)
    ld t5, -32(fp)
    sd t5, -48(fp)
    li t0, 4
    ld t4, -48(fp)
    sd t0, 0(t4)
    ld t0, -32(fp)
    addi t0, t0, 8
    sd t0, -32(fp)
    # x = $copy _tmp1
    ld t3, -32(fp)
    sd t3, -40(fp)
    ld a0, -40(fp)
    jal zero, bar_epilogue

bar_epilogue:

    addi sp, sp, 48
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl main
main:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -32
    jal zero, main_entry
main_entry:
    addi t4, zero, 0
    sd t4, -32(fp)
    sd zero, -24(fp)
    jal ra, _cflat_init_gc
    # _const_50 = $const 50
    li t4, 50
    sd t4, -32(fp)
    # $call bar()
    jal ra, bar
    ld t4, -32(fp)
    addi a0, t4, 0
    jal zero, main_epilogue

main_epilogue:

    addi sp, sp, 32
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


