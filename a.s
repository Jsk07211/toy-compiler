	.section .data
.globl _arr_test
_arr_test:
    .quad arr_test
.globl _baz
_baz:
    .quad baz
.globl _main
_main:
    .quad main
.globl _ptr_test
_ptr_test:
    .quad ptr_test
	.section .rodata

out_of_bounds_msg:
    .asciz "out-of-bounds array access"
invalid_array_length_msg:
    .asciz "invalid allocation amount"


	.text
	.section .text
    .globl arr_test
arr_test:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -112
    jal zero, arr_test_entry
arr_test_entry:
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
    addi t4, zero, 0
    sd t4, -104(fp)
    addi t4, zero, 0
    sd t4, -112(fp)
    # _const_0 = $const 0
    li t4, 0
    sd t4, -24(fp)
    # _const_4 = $const 4
    li t4, 4
    sd t4, -32(fp)
    # _tmp1 = $alloc_array _const_4 int
    ld t4, -32(fp)
    ble t4, zero, .invalid_array_length
    li t0, 2305843009213693952
    ld t4, -32(fp)
    bge t4, t0, .invalid_array_length
    ld t4, -32(fp)
    addi t0, t4, 1
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -40(fp)
    ld t4, -32(fp)
    slli t0, t4, 3
    li t1, 2
    add t0, t0, t1
    ld t4, -40(fp)
    sd t0, 0(t4)
    ld t4, -40(fp)
    addi t4, t4, 8
    sd t4, -40(fp)
    # a = $copy _tmp1
    ld t4, -40(fp)
    addi t4, t4, 0
    sd t4, -80(fp)
    # _tmp2 = $alloc_array _const_4 &int
    ld t4, -32(fp)
    ble t4, zero, .invalid_array_length
    li t0, 2305843009213693952
    ld t4, -32(fp)
    bge t4, t0, .invalid_array_length
    ld t4, -32(fp)
    addi t0, t4, 1
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -48(fp)
    ld t4, -32(fp)
    slli t0, t4, 3
    li t1, 6
    add t0, t0, t1
    ld t4, -48(fp)
    sd t0, 0(t4)
    ld t4, -48(fp)
    addi t4, t4, 8
    sd t4, -48(fp)
    # b = $copy _tmp2
    ld t4, -48(fp)
    addi t4, t4, 0
    sd t4, -88(fp)
    # _tmp3 = $alloc_array _const_4 &() -> &int
    ld t4, -32(fp)
    ble t4, zero, .invalid_array_length
    li t0, 2305843009213693952
    ld t4, -32(fp)
    bge t4, t0, .invalid_array_length
    ld t4, -32(fp)
    addi t0, t4, 1
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -56(fp)
    ld t4, -32(fp)
    slli t0, t4, 3
    li t1, 6
    add t0, t0, t1
    ld t4, -56(fp)
    sd t0, 0(t4)
    ld t4, -56(fp)
    addi t4, t4, 8
    sd t4, -56(fp)
    # c = $copy _tmp3
    ld t4, -56(fp)
    addi t4, t4, 0
    sd t4, -96(fp)
    # _tmp4 = $alloc_array _const_4 &foo
    ld t4, -32(fp)
    ble t4, zero, .invalid_array_length
    li t0, 2305843009213693952
    ld t4, -32(fp)
    bge t4, t0, .invalid_array_length
    ld t4, -32(fp)
    addi t0, t4, 1
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -64(fp)
    ld t4, -32(fp)
    slli t0, t4, 3
    li t1, 6
    add t0, t0, t1
    ld t4, -64(fp)
    sd t0, 0(t4)
    ld t4, -64(fp)
    addi t4, t4, 8
    sd t4, -64(fp)
    # d = $copy _tmp4
    ld t4, -64(fp)
    addi t4, t4, 0
    sd t4, -104(fp)
    # _tmp5 = $alloc_array _const_4 [bar]
    ld t4, -32(fp)
    ble t4, zero, .invalid_array_length
    li t0, 2305843009213693952
    ld t4, -32(fp)
    bge t4, t0, .invalid_array_length
    ld t4, -32(fp)
    addi t0, t4, 1
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -72(fp)
    ld t4, -32(fp)
    slli t0, t4, 3
    li t1, 6
    add t0, t0, t1
    ld t4, -72(fp)
    sd t0, 0(t4)
    ld t4, -72(fp)
    addi t4, t4, 8
    sd t4, -72(fp)
    # e = $copy _tmp5
    ld t4, -72(fp)
    addi t4, t4, 0
    sd t4, -112(fp)
    ld t4, -24(fp)
    addi a0, t4, 0
    jal zero, arr_test_epilogue

arr_test_epilogue:

    addi sp, sp, 112
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl baz
baz:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -16
    jal zero, baz_entry
baz_entry:
    addi a0, zero, 0
    jal zero, baz_epilogue

baz_epilogue:

    addi sp, sp, 16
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
    sd t4, -24(fp)
    # _const_0 = $const 0
    li t4, 0
    sd t4, -24(fp)
    # $call arr_test()
    jal ra, arr_test
    # $call ptr_test()
    jal ra, ptr_test
    ld t4, -24(fp)
    addi a0, t4, 0
    jal zero, main_epilogue

main_epilogue:

    addi sp, sp, 32
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl ptr_test
ptr_test:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -112
    jal zero, ptr_test_entry
ptr_test_entry:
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
    addi t4, zero, 0
    sd t4, -104(fp)
    # _const_0 = $const 0
    li t4, 0
    sd t4, -24(fp)
    # _tmp1 = $alloc_single int
    li t0, 2
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -32(fp)
    li t1, 4
    add t0, t0, t1
    ld t4, -32(fp)
    sd t0, 0(t4)
    ld t4, -32(fp)
    addi t4, t4, 8
    sd t4, -32(fp)
    # a = $copy _tmp1
    ld t4, -32(fp)
    addi t4, t4, 0
    sd t4, -72(fp)
    # _tmp2 = $alloc_single &int
    li t0, 2
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -40(fp)
    li t1, 260
    add t0, t0, t1
    ld t4, -40(fp)
    sd t0, 0(t4)
    ld t4, -40(fp)
    addi t4, t4, 8
    sd t4, -40(fp)
    # b = $copy _tmp2
    ld t4, -40(fp)
    addi t4, t4, 0
    sd t4, -80(fp)
    # _tmp3 = $alloc_single &() -> &int
    li t0, 2
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -48(fp)
    li t1, 260
    add t0, t0, t1
    ld t4, -48(fp)
    sd t0, 0(t4)
    ld t4, -48(fp)
    addi t4, t4, 8
    sd t4, -48(fp)
    # c = $copy _tmp3
    ld t4, -48(fp)
    addi t4, t4, 0
    sd t4, -88(fp)
    # _tmp4 = $alloc_single foo
    li t0, 3
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -56(fp)
    li t1, 264
    add t0, t0, t1
    ld t4, -56(fp)
    sd t0, 0(t4)
    ld t4, -56(fp)
    addi t4, t4, 8
    sd t4, -56(fp)
    # d = $copy _tmp4
    ld t4, -56(fp)
    addi t4, t4, 0
    sd t4, -96(fp)
    # _tmp5 = $alloc_single bar
    li t0, 4
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -64(fp)
    li t1, 780
    add t0, t0, t1
    ld t4, -64(fp)
    sd t0, 0(t4)
    ld t4, -64(fp)
    addi t4, t4, 8
    sd t4, -64(fp)
    # e = $copy _tmp5
    ld t4, -64(fp)
    addi t4, t4, 0
    sd t4, -104(fp)
    ld t4, -24(fp)
    addi a0, t4, 0
    jal zero, ptr_test_epilogue

ptr_test_epilogue:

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


