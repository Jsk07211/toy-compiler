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

    sd fp, (sp)
    addi fp, sp, 0
    addi sp, sp, -32
    jal zero, foo_entry
foo_entry:
    addi t4, zero, 0
    sd t4, -8(fp)
    addi t4, zero, 0
    sd t4, -16(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -8(fp)
    ld t4, -8(fp)
    addi a0, t4, 0
    jal zero, foo_epilogue

foo_epilogue:

    addi sp, sp, 32
    ld fp, (sp)
    jr ra

    .globl main
main:

    sd fp, (sp)
    addi fp, sp, 0
    addi sp, sp, -32
    jal zero, main_entry
main_entry:
    addi t4, zero, 0
    sd t4, -8(fp)
    addi t4, zero, 0
    sd t4, -16(fp)
    # _const_5 = $const 5
    li t4, 5
    sd t4, -8(fp)
    ld t4, -8(fp)
    addi a0, t4, 0
    jal zero, main_epilogue

main_epilogue:

    addi sp, sp, 32
    ld fp, (sp)
    jr ra


    .text
    .align 8
.out_of_bounds:
    la a0, out_of_bounds_msg
    call _cflat_panic
.invalid_array_length:
    la a0, invalid_array_length_msg
    call _cflat_panic