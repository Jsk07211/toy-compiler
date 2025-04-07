	.section .data
.globl _drawRectangle
_drawRectangle:
    .quad drawRectangle
.globl _main
_main:
    .quad main
.globl _mkCanvas
_mkCanvas:
    .quad mkCanvas
.globl _printCanvas
_printCanvas:
    .quad printCanvas
.globl _rectangle
_rectangle:
    .quad rectangle
	.section .rodata

out_of_bounds_msg:
    .asciz "out-of-bounds array access"
invalid_array_length_msg:
    .asciz "invalid allocation amount"


	.text
	.section .text
    .globl drawRectangle
drawRectangle:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -144
    jal zero, drawRectangle_entry
drawRectangle_entry:
    # Local "_const_0" : Virtual(0)
    addi t4, zero, 0
    sd t4, -24(fp)
    # Local "_const_1" : Virtual(1)
    addi t4, zero, 0
    sd t4, -32(fp)
    # Local "_inner1" : Virtual(2)
    addi t4, zero, 0
    sd t4, -40(fp)
    # Local "_inner6" : Virtual(3)
    addi t4, zero, 0
    sd t4, -48(fp)
    # Local "_inner8" : Virtual(4)
    addi t4, zero, 0
    sd t4, -56(fp)
    # Local "_tmp2" : Virtual(5)
    addi t4, zero, 0
    sd t4, -64(fp)
    # Local "_tmp3" : Virtual(6)
    addi t4, zero, 0
    sd t4, -72(fp)
    # Local "_tmp4" : Virtual(7)
    addi t4, zero, 0
    sd t4, -80(fp)
    # Local "_tmp5" : Virtual(8)
    addi t4, zero, 0
    sd t4, -88(fp)
    # Local "_tmp7" : Virtual(9)
    addi t4, zero, 0
    sd t4, -96(fp)
    # Local "_tmp9" : Virtual(10)
    addi t4, zero, 0
    sd t4, -104(fp)
    # Local "i" : Virtual(11)
    addi t4, zero, 0
    sd t4, -112(fp)
    # Local "j" : Virtual(12)
    addi t4, zero, 0
    sd t4, -120(fp)
    # _const_0 = $const 0
    li t4, 0
    sd t4, -24(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -32(fp)
    # $call print_num(i)
    sd a0, 0(sp)
    sd a1, 8(sp)
    ld t4, -112(fp)
    addi a0, t4, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    # $call print_num(j)
    sd a0, 0(sp)
    sd a1, 8(sp)
    ld t4, -120(fp)
    addi a0, t4, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    # _inner1 = $gfp rect shape::y
    addi t4, a1, 40
    sd t4, -40(fp)
    # _tmp2 = $load _inner1
    # "_tmp2", src: "_inner1"
    ld t4, -40(fp)
    ld t5, 0(t4)
    sd t5, -64(fp)
    # $call print_num(_tmp2)
    sd a0, 0(sp)
    sd a1, 8(sp)
    ld t4, -64(fp)
    addi a0, t4, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    # _inner1 = $gfp rect shape::h
    addi t4, a1, 8
    sd t4, -40(fp)
    # _tmp2 = $load _inner1
    # "_tmp2", src: "_inner1"
    ld t4, -40(fp)
    ld t5, 0(t4)
    sd t5, -64(fp)
    # $call print_num(_tmp2)
    sd a0, 0(sp)
    sd a1, 8(sp)
    ld t4, -64(fp)
    addi a0, t4, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    # _inner1 = $gfp canvas canvas::height
    addi t4, a0, 8
    sd t4, -40(fp)
    # _tmp2 = $load _inner1
    # "_tmp2", src: "_inner1"
    ld t4, -40(fp)
    ld t5, 0(t4)
    sd t5, -64(fp)
    # $call print_num(_tmp2)
    sd a0, 0(sp)
    sd a1, 8(sp)
    ld t4, -64(fp)
    addi a0, t4, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    jal zero, drawRectangle_lbl1
drawRectangle_lbl1:
    # _inner1 = $gfp rect shape::h
    addi t4, a1, 8
    sd t4, -40(fp)
    # _tmp2 = $load _inner1
    # "_tmp2", src: "_inner1"
    ld t4, -40(fp)
    ld t5, 0(t4)
    sd t5, -64(fp)
    # _tmp3 = $cmp lt i _tmp2
    ld t4, -112(fp)
    ld t5, -64(fp)
    sub t0, t4, t5
    sltz t0, t0
    addi t4, t0, 0
    sd t4, -72(fp)
    # _inner1 = $gfp rect shape::y
    addi t4, a1, 40
    sd t4, -40(fp)
    # _tmp2 = $load _inner1
    # "_tmp2", src: "_inner1"
    ld t4, -40(fp)
    ld t5, 0(t4)
    sd t5, -64(fp)
    # _tmp4 = $arith add i _tmp2
    ld t4, -112(fp)
    ld t5, -64(fp)
    add t4, t4, t5
    sd t4, -80(fp)
    # _inner1 = $gfp canvas canvas::height
    addi t4, a0, 8
    sd t4, -40(fp)
    # _tmp2 = $load _inner1
    # "_tmp2", src: "_inner1"
    ld t4, -40(fp)
    ld t5, 0(t4)
    sd t5, -64(fp)
    # _tmp5 = $cmp lt _tmp4 _tmp2
    ld t4, -80(fp)
    ld t5, -64(fp)
    sub t0, t4, t5
    sltz t0, t0
    addi t4, t0, 0
    sd t4, -88(fp)
    ld t4, -72(fp)
    bne t4, zero, drawRectangle_lbl4
    jal zero, drawRectangle_lbl5
drawRectangle_lbl10:
    # _tmp5 = $copy _tmp4
    ld t4, -80(fp)
    addi t4, t4, 0
    sd t4, -88(fp)
    jal zero, drawRectangle_lbl12
drawRectangle_lbl11:
    # _tmp5 = $copy _tmp5
    ld t4, -88(fp)
    addi t4, t4, 0
    sd t4, -88(fp)
    jal zero, drawRectangle_lbl12
drawRectangle_lbl12:
    ld t4, -88(fp)
    bne t4, zero, drawRectangle_lbl8
    jal zero, drawRectangle_lbl9
drawRectangle_lbl2:
    # j = $copy _const_0
    ld t4, -24(fp)
    addi t4, t4, 0
    sd t4, -120(fp)
    jal zero, drawRectangle_lbl7
drawRectangle_lbl3:
    ld t4, -24(fp)
    addi a0, t4, 0
    jal zero, drawRectangle_epilogue
drawRectangle_lbl4:
    # _tmp3 = $copy _tmp5
    ld t4, -88(fp)
    addi t4, t4, 0
    sd t4, -72(fp)
    jal zero, drawRectangle_lbl6
drawRectangle_lbl5:
    # _tmp3 = $copy _tmp3
    ld t4, -72(fp)
    addi t4, t4, 0
    sd t4, -72(fp)
    jal zero, drawRectangle_lbl6
drawRectangle_lbl6:
    ld t4, -72(fp)
    bne t4, zero, drawRectangle_lbl2
    jal zero, drawRectangle_lbl3
drawRectangle_lbl7:
    # _inner1 = $gfp rect shape::w
    addi t4, a1, 24
    sd t4, -40(fp)
    # _tmp3 = $load _inner1
    # "_tmp3", src: "_inner1"
    ld t4, -40(fp)
    ld t5, 0(t4)
    sd t5, -72(fp)
    # _tmp5 = $cmp lt j _tmp3
    ld t4, -120(fp)
    ld t5, -72(fp)
    sub t0, t4, t5
    sltz t0, t0
    addi t4, t0, 0
    sd t4, -88(fp)
    # _inner1 = $gfp rect shape::x
    addi t4, a1, 32
    sd t4, -40(fp)
    # _tmp3 = $load _inner1
    # "_tmp3", src: "_inner1"
    ld t4, -40(fp)
    ld t5, 0(t4)
    sd t5, -72(fp)
    # _tmp2 = $arith add j _tmp3
    ld t4, -120(fp)
    ld t5, -72(fp)
    add t4, t4, t5
    sd t4, -64(fp)
    # _inner1 = $gfp canvas canvas::width
    addi t4, a0, 16
    sd t4, -40(fp)
    # _tmp3 = $load _inner1
    # "_tmp3", src: "_inner1"
    ld t4, -40(fp)
    ld t5, 0(t4)
    sd t5, -72(fp)
    # _tmp4 = $cmp lt _tmp2 _tmp3
    ld t4, -64(fp)
    ld t5, -72(fp)
    sub t0, t4, t5
    sltz t0, t0
    addi t4, t0, 0
    sd t4, -80(fp)
    ld t4, -88(fp)
    bne t4, zero, drawRectangle_lbl10
    jal zero, drawRectangle_lbl11
drawRectangle_lbl8:
    # _inner6 = $gfp canvas canvas::data
    addi t4, a0, 0
    sd t4, -48(fp)
    # _tmp7 = $load _inner6
    # "_tmp7", src: "_inner6"
    ld t4, -48(fp)
    ld t5, 0(t4)
    sd t5, -96(fp)
    # _inner1 = $gfp rect shape::y
    addi t4, a1, 40
    sd t4, -40(fp)
    # _tmp5 = $load _inner1
    # "_tmp5", src: "_inner1"
    ld t4, -40(fp)
    ld t5, 0(t4)
    sd t5, -88(fp)
    # _tmp4 = $arith add i _tmp5
    ld t4, -112(fp)
    ld t5, -88(fp)
    add t4, t4, t5
    sd t4, -80(fp)
    # _inner8 = $gep _tmp7 _tmp4 [true]
    # arr ptr: Virtual(9)
    ld t4, -96(fp)
    ld t0, -8(t4)
    srli t0, t0, 3
    # ptr==Virtual(9)
    ld t4, -80(fp)
    blt t4, zero, .out_of_bounds
    ld t5, -80(fp)
    ble t0, t5, .out_of_bounds
    ld t4, -80(fp)
    slli t0, t4, 3
    ld t4, -96(fp)
    add t4, t4, t0
    sd t4, -56(fp)
    # _tmp9 = $load _inner8
    # "_tmp9", src: "_inner8"
    ld t4, -56(fp)
    ld t5, 0(t4)
    sd t5, -104(fp)
    # _inner1 = $gfp rect shape::x
    addi t4, a1, 32
    sd t4, -40(fp)
    # _tmp4 = $load _inner1
    # "_tmp4", src: "_inner1"
    ld t4, -40(fp)
    ld t5, 0(t4)
    sd t5, -80(fp)
    # _tmp5 = $arith add j _tmp4
    ld t4, -120(fp)
    ld t5, -80(fp)
    add t4, t4, t5
    sd t4, -88(fp)
    # _inner1 = $gep _tmp9 _tmp5 [true]
    # arr ptr: Virtual(10)
    ld t4, -104(fp)
    ld t0, -8(t4)
    srli t0, t0, 3
    # ptr==Virtual(10)
    ld t4, -88(fp)
    blt t4, zero, .out_of_bounds
    ld t5, -88(fp)
    ble t0, t5, .out_of_bounds
    ld t4, -88(fp)
    slli t0, t4, 3
    ld t4, -104(fp)
    add t4, t4, t0
    sd t4, -40(fp)
    # $store _inner1 _const_1
    ld t4, -40(fp)
    ld t5, -32(fp)
    sd t5, 0(t4)
    # _tmp5 = $arith add j _const_1
    ld t4, -120(fp)
    ld t5, -32(fp)
    add t4, t4, t5
    sd t4, -88(fp)
    # j = $copy _tmp5
    ld t4, -88(fp)
    addi t4, t4, 0
    sd t4, -120(fp)
    jal zero, drawRectangle_lbl7
drawRectangle_lbl9:
    # _tmp5 = $arith add i _const_1
    ld t4, -112(fp)
    ld t5, -32(fp)
    add t4, t4, t5
    sd t4, -88(fp)
    # i = $copy _tmp5
    ld t4, -88(fp)
    addi t4, t4, 0
    sd t4, -112(fp)
    jal zero, drawRectangle_lbl1

drawRectangle_epilogue:

    addi sp, sp, 144
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl main
main:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -160
    jal zero, main_entry
main_entry:
    # Local "_const_0" : Virtual(0)
    addi t4, zero, 0
    sd t4, -24(fp)
    # Local "_const_1" : Virtual(1)
    addi t4, zero, 0
    sd t4, -32(fp)
    # Local "_const_10" : Virtual(2)
    addi t4, zero, 0
    sd t4, -40(fp)
    # Local "_const_100" : Virtual(3)
    addi t4, zero, 0
    sd t4, -48(fp)
    # Local "_const_20" : Virtual(4)
    addi t4, zero, 0
    sd t4, -56(fp)
    # Local "_const_50" : Virtual(5)
    addi t4, zero, 0
    sd t4, -64(fp)
    # Local "_const_6" : Virtual(6)
    addi t4, zero, 0
    sd t4, -72(fp)
    # Local "_inner4" : Virtual(7)
    addi t4, zero, 0
    sd t4, -80(fp)
    # Local "_inner6" : Virtual(8)
    addi t4, zero, 0
    sd t4, -88(fp)
    # Local "_tmp1" : Virtual(9)
    addi t4, zero, 0
    sd t4, -96(fp)
    # Local "_tmp2" : Virtual(10)
    addi t4, zero, 0
    sd t4, -104(fp)
    # Local "_tmp3" : Virtual(11)
    addi t4, zero, 0
    sd t4, -112(fp)
    # Local "_tmp5" : Virtual(12)
    addi t4, zero, 0
    sd t4, -120(fp)
    # Local "_tmp7" : Virtual(13)
    addi t4, zero, 0
    sd t4, -128(fp)
    # Local "canvas" : Virtual(14)
    addi t4, zero, 0
    sd t4, -136(fp)
    # Local "i" : Virtual(15)
    addi t4, zero, 0
    sd t4, -144(fp)
    # Local "shapes" : Virtual(16)
    addi t4, zero, 0
    sd t4, -152(fp)
    # _const_0 = $const 0
    li t4, 0
    sd t4, -24(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -32(fp)
    # _const_10 = $const 10
    li t4, 10
    sd t4, -40(fp)
    # _const_100 = $const 100
    li t4, 100
    sd t4, -48(fp)
    # _const_20 = $const 20
    li t4, 20
    sd t4, -56(fp)
    # _const_50 = $const 50
    li t4, 50
    sd t4, -64(fp)
    # _const_6 = $const 6
    li t4, 6
    sd t4, -72(fp)
    # _tmp1 = $call mkCanvas(_const_100, _const_50)
    ld t4, -48(fp)
    addi a0, t4, 0
    ld t4, -64(fp)
    addi a1, t4, 0
    jal ra, mkCanvas
    addi t4, a0, 0
    sd t4, -96(fp)
    # canvas = $copy _tmp1
    ld t4, -96(fp)
    addi t4, t4, 0
    sd t4, -136(fp)
    # $call print_char(_const_10)
    ld t4, -40(fp)
    addi a0, t4, 0
    jal ra, print_char
    # _tmp2 = $alloc_array _const_6 &shape
    ld t4, -72(fp)
    ble t4, zero, .invalid_array_length
    li t0, 2305843009213693952
    ld t4, -72(fp)
    bge t4, t0, .invalid_array_length
    ld t4, -72(fp)
    slli t0, t4, 3
    addi t0, t0, 8
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -104(fp)
    # header: 6
    ld t4, -72(fp)
    slli t0, t4, 3
    li t1, 6
    add t0, t0, t1
    ld t4, -104(fp)
    sd t0, 0(t4)
    ld t4, -104(fp)
    addi t4, t4, 8
    sd t4, -104(fp)
    # shapes = $copy _tmp2
    ld t4, -104(fp)
    addi t4, t4, 0
    sd t4, -152(fp)
    # _tmp3 = $call rectangle(_const_20, _const_20, _const_10, _const_20)
    ld t4, -56(fp)
    addi a0, t4, 0
    ld t4, -56(fp)
    addi a1, t4, 0
    ld t4, -40(fp)
    addi a2, t4, 0
    ld t4, -56(fp)
    addi a3, t4, 0
    jal ra, rectangle
    addi t4, a0, 0
    sd t4, -112(fp)
    # _inner4 = $gep shapes _const_0 [true]
    # arr ptr: Virtual(16)
    ld t4, -152(fp)
    ld t0, -8(t4)
    srli t0, t0, 3
    # ptr==Virtual(16)
    ld t4, -24(fp)
    blt t4, zero, .out_of_bounds
    ld t5, -24(fp)
    ble t0, t5, .out_of_bounds
    ld t4, -24(fp)
    slli t0, t4, 3
    ld t4, -152(fp)
    add t4, t4, t0
    sd t4, -80(fp)
    # $store _inner4 _tmp3
    ld t4, -80(fp)
    ld t5, -112(fp)
    sd t5, 0(t4)
    jal zero, main_lbl1
main_lbl1:
    # _tmp5 = $cmp gt _const_1 i
    ld t4, -32(fp)
    ld t5, -144(fp)
    sub t0, t4, t5
    sgtz t0, t0
    addi t4, t0, 0
    sd t4, -120(fp)
    ld t4, -120(fp)
    bne t4, zero, main_lbl2
    jal zero, main_lbl3
main_lbl2:
    # _inner4 = $gep shapes i [true]
    # arr ptr: Virtual(16)
    ld t4, -152(fp)
    ld t0, -8(t4)
    srli t0, t0, 3
    # ptr==Virtual(16)
    ld t4, -144(fp)
    blt t4, zero, .out_of_bounds
    ld t5, -144(fp)
    ble t0, t5, .out_of_bounds
    ld t4, -144(fp)
    slli t0, t4, 3
    ld t4, -152(fp)
    add t4, t4, t0
    sd t4, -80(fp)
    # _tmp3 = $load _inner4
    # "_tmp3", src: "_inner4"
    ld t4, -80(fp)
    ld t5, 0(t4)
    sd t5, -112(fp)
    # _inner6 = $gfp _tmp3 shape::draw
    ld t4, -112(fp)
    addi t4, t4, 0
    sd t4, -88(fp)
    # _tmp7 = $load _inner6
    # "_tmp7", src: "_inner6"
    ld t4, -88(fp)
    ld t5, 0(t4)
    sd t5, -128(fp)
    # _inner4 = $gep shapes i [true]
    # arr ptr: Virtual(16)
    ld t4, -152(fp)
    ld t0, -8(t4)
    srli t0, t0, 3
    # ptr==Virtual(16)
    ld t4, -144(fp)
    blt t4, zero, .out_of_bounds
    ld t5, -144(fp)
    ble t0, t5, .out_of_bounds
    ld t4, -144(fp)
    slli t0, t4, 3
    ld t4, -152(fp)
    add t4, t4, t0
    sd t4, -80(fp)
    # _tmp3 = $load _inner4
    # "_tmp3", src: "_inner4"
    ld t4, -80(fp)
    ld t5, 0(t4)
    sd t5, -112(fp)
    # $call _tmp7(canvas, _tmp3)
    ld t4, -136(fp)
    addi a0, t4, 0
    ld t4, -112(fp)
    addi a1, t4, 0
    ld t4, -128(fp)
    jalr ra, t4
    # _tmp5 = $arith add i _const_1
    ld t4, -144(fp)
    ld t5, -32(fp)
    add t4, t4, t5
    sd t4, -120(fp)
    # i = $copy _tmp5
    ld t4, -120(fp)
    addi t4, t4, 0
    sd t4, -144(fp)
    jal zero, main_lbl1
main_lbl3:
    # $call printCanvas(canvas)
    ld t4, -136(fp)
    addi a0, t4, 0
    jal ra, printCanvas
    ld t4, -24(fp)
    addi a0, t4, 0
    jal zero, main_epilogue

main_epilogue:

    addi sp, sp, 160
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl mkCanvas
mkCanvas:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -128
    jal zero, mkCanvas_entry
mkCanvas_entry:
    # Local "_const_1" : Virtual(0)
    addi t4, zero, 0
    sd t4, -24(fp)
    # Local "_const_10" : Virtual(1)
    addi t4, zero, 0
    sd t4, -32(fp)
    # Local "_inner4" : Virtual(2)
    addi t4, zero, 0
    sd t4, -40(fp)
    # Local "_inner6" : Virtual(3)
    addi t4, zero, 0
    sd t4, -48(fp)
    # Local "_inner7" : Virtual(4)
    addi t4, zero, 0
    sd t4, -56(fp)
    # Local "_tmp1" : Virtual(5)
    addi t4, zero, 0
    sd t4, -64(fp)
    # Local "_tmp2" : Virtual(6)
    addi t4, zero, 0
    sd t4, -72(fp)
    # Local "_tmp3" : Virtual(7)
    addi t4, zero, 0
    sd t4, -80(fp)
    # Local "_tmp5" : Virtual(8)
    addi t4, zero, 0
    sd t4, -88(fp)
    # Local "canvas" : Virtual(9)
    addi t4, zero, 0
    sd t4, -96(fp)
    # Local "data" : Virtual(10)
    addi t4, zero, 0
    sd t4, -104(fp)
    # Local "i" : Virtual(11)
    addi t4, zero, 0
    sd t4, -112(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -24(fp)
    # _const_10 = $const 10
    li t4, 10
    sd t4, -32(fp)
    # _tmp1 = $alloc_array y [int]
    ble a1, zero, .invalid_array_length
    li t0, 2305843009213693952
    bge a1, t0, .invalid_array_length
    slli t0, a1, 3
    addi t0, t0, 8
    sd a0, 0(sp)
    sd a1, 8(sp)
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -64(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    # header: 6
    slli t0, a1, 3
    li t1, 6
    add t0, t0, t1
    ld t4, -64(fp)
    sd t0, 0(t4)
    ld t4, -64(fp)
    addi t4, t4, 8
    sd t4, -64(fp)
    # data = $copy _tmp1
    ld t4, -64(fp)
    addi t4, t4, 0
    sd t4, -104(fp)
    # $call print_num(_const_10)
    sd a0, 0(sp)
    sd a1, 8(sp)
    ld t4, -32(fp)
    addi a0, t4, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    jal zero, mkCanvas_lbl1
mkCanvas_lbl1:
    # _tmp2 = $cmp lt i y
    ld t4, -112(fp)
    sub t0, t4, a1
    sltz t0, t0
    addi t4, t0, 0
    sd t4, -72(fp)
    ld t4, -72(fp)
    bne t4, zero, mkCanvas_lbl2
    jal zero, mkCanvas_lbl3
mkCanvas_lbl2:
    # _tmp3 = $alloc_array x int
    ble a0, zero, .invalid_array_length
    li t0, 2305843009213693952
    bge a0, t0, .invalid_array_length
    slli t0, a0, 3
    addi t0, t0, 8
    sd a0, 0(sp)
    sd a1, 8(sp)
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -80(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    # header: 2
    slli t0, a0, 3
    li t1, 2
    add t0, t0, t1
    ld t4, -80(fp)
    sd t0, 0(t4)
    ld t4, -80(fp)
    addi t4, t4, 8
    sd t4, -80(fp)
    # _inner4 = $gep data i [true]
    # arr ptr: Virtual(10)
    ld t4, -104(fp)
    ld t0, -8(t4)
    srli t0, t0, 3
    # ptr==Virtual(10)
    ld t4, -112(fp)
    blt t4, zero, .out_of_bounds
    ld t5, -112(fp)
    ble t0, t5, .out_of_bounds
    ld t4, -112(fp)
    slli t0, t4, 3
    ld t4, -104(fp)
    add t4, t4, t0
    sd t4, -40(fp)
    # $store _inner4 _tmp3
    ld t4, -40(fp)
    ld t5, -80(fp)
    sd t5, 0(t4)
    # _tmp2 = $arith add i _const_1
    ld t4, -112(fp)
    ld t5, -24(fp)
    add t4, t4, t5
    sd t4, -72(fp)
    # i = $copy _tmp2
    ld t4, -72(fp)
    addi t4, t4, 0
    sd t4, -112(fp)
    jal zero, mkCanvas_lbl1
mkCanvas_lbl3:
    # _tmp5 = $alloc_single canvas
    li t0, 16
    sd a0, 0(sp)
    sd a1, 8(sp)
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -88(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    # header: 268
    li t1, 268
    add t0, t0, t1
    ld t4, -88(fp)
    sd t0, 0(t4)
    ld t4, -88(fp)
    addi t4, t4, 8
    sd t4, -88(fp)
    # canvas = $copy _tmp5
    ld t4, -88(fp)
    addi t4, t4, 0
    sd t4, -96(fp)
    # _inner6 = $gfp canvas canvas::data
    ld t4, -96(fp)
    addi t4, t4, 0
    sd t4, -48(fp)
    # $store _inner6 data
    ld t4, -48(fp)
    ld t5, -104(fp)
    sd t5, 0(t4)
    # _inner7 = $gfp canvas canvas::height
    ld t4, -96(fp)
    addi t4, t4, 8
    sd t4, -56(fp)
    # $store _inner7 y
    ld t4, -56(fp)
    sd a1, 0(t4)
    # _inner7 = $gfp canvas canvas::width
    ld t4, -96(fp)
    addi t4, t4, 16
    sd t4, -56(fp)
    # $store _inner7 x
    ld t4, -56(fp)
    sd a0, 0(t4)
    ld t4, -96(fp)
    addi a0, t4, 0
    jal zero, mkCanvas_epilogue

mkCanvas_epilogue:

    addi sp, sp, 128
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl printCanvas
printCanvas:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -176
    jal zero, printCanvas_entry
printCanvas_entry:
    # Local "_const_0" : Virtual(0)
    addi t4, zero, 0
    sd t4, -24(fp)
    # Local "_const_1" : Virtual(1)
    addi t4, zero, 0
    sd t4, -32(fp)
    # Local "_const_10" : Virtual(2)
    addi t4, zero, 0
    sd t4, -40(fp)
    # Local "_const_124" : Virtual(3)
    addi t4, zero, 0
    sd t4, -48(fp)
    # Local "_const_32" : Virtual(4)
    addi t4, zero, 0
    sd t4, -56(fp)
    # Local "_const_43" : Virtual(5)
    addi t4, zero, 0
    sd t4, -64(fp)
    # Local "_const_45" : Virtual(6)
    addi t4, zero, 0
    sd t4, -72(fp)
    # Local "_const_46" : Virtual(7)
    addi t4, zero, 0
    sd t4, -80(fp)
    # Local "_inner1" : Virtual(8)
    addi t4, zero, 0
    sd t4, -88(fp)
    # Local "_inner4" : Virtual(9)
    addi t4, zero, 0
    sd t4, -96(fp)
    # Local "_inner6" : Virtual(10)
    addi t4, zero, 0
    sd t4, -104(fp)
    # Local "_tmp2" : Virtual(11)
    addi t4, zero, 0
    sd t4, -112(fp)
    # Local "_tmp3" : Virtual(12)
    addi t4, zero, 0
    sd t4, -120(fp)
    # Local "_tmp5" : Virtual(13)
    addi t4, zero, 0
    sd t4, -128(fp)
    # Local "_tmp7" : Virtual(14)
    addi t4, zero, 0
    sd t4, -136(fp)
    # Local "i" : Virtual(15)
    addi t4, zero, 0
    sd t4, -144(fp)
    # Local "j" : Virtual(16)
    addi t4, zero, 0
    sd t4, -152(fp)
    # _const_0 = $const 0
    li t4, 0
    sd t4, -24(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -32(fp)
    # _const_10 = $const 10
    li t4, 10
    sd t4, -40(fp)
    # _const_124 = $const 124
    li t4, 124
    sd t4, -48(fp)
    # _const_32 = $const 32
    li t4, 32
    sd t4, -56(fp)
    # _const_43 = $const 43
    li t4, 43
    sd t4, -64(fp)
    # _const_45 = $const 45
    li t4, 45
    sd t4, -72(fp)
    # _const_46 = $const 46
    li t4, 46
    sd t4, -80(fp)
    # $call print_char(_const_43)
    sd a0, 0(sp)
    ld t4, -64(fp)
    addi a0, t4, 0
    jal ra, print_char
    ld a0, 0(sp)
    # j = $copy _const_0
    ld t4, -24(fp)
    addi t4, t4, 0
    sd t4, -152(fp)
    jal zero, printCanvas_lbl1
printCanvas_lbl1:
    # _inner1 = $gfp canvas canvas::width
    addi t4, a0, 16
    sd t4, -88(fp)
    # _tmp2 = $load _inner1
    # "_tmp2", src: "_inner1"
    ld t4, -88(fp)
    ld t5, 0(t4)
    sd t5, -112(fp)
    # _tmp3 = $cmp lt j _tmp2
    ld t4, -152(fp)
    ld t5, -112(fp)
    sub t0, t4, t5
    sltz t0, t0
    addi t4, t0, 0
    sd t4, -120(fp)
    ld t4, -120(fp)
    bne t4, zero, printCanvas_lbl2
    jal zero, printCanvas_lbl3
printCanvas_lbl10:
    # $call print_char(_const_46)
    sd a0, 0(sp)
    ld t4, -80(fp)
    addi a0, t4, 0
    jal ra, print_char
    ld a0, 0(sp)
    jal zero, printCanvas_lbl12
printCanvas_lbl11:
    # $call print_char(_const_32)
    sd a0, 0(sp)
    ld t4, -56(fp)
    addi a0, t4, 0
    jal ra, print_char
    ld a0, 0(sp)
    jal zero, printCanvas_lbl12
printCanvas_lbl12:
    # _tmp3 = $arith add j _const_1
    ld t4, -152(fp)
    ld t5, -32(fp)
    add t4, t4, t5
    sd t4, -120(fp)
    # j = $copy _tmp3
    ld t4, -120(fp)
    addi t4, t4, 0
    sd t4, -152(fp)
    jal zero, printCanvas_lbl7
printCanvas_lbl13:
    # _inner1 = $gfp canvas canvas::width
    addi t4, a0, 16
    sd t4, -88(fp)
    # _tmp3 = $load _inner1
    # "_tmp3", src: "_inner1"
    ld t4, -88(fp)
    ld t5, 0(t4)
    sd t5, -120(fp)
    # _tmp2 = $cmp lt j _tmp3
    ld t4, -152(fp)
    ld t5, -120(fp)
    sub t0, t4, t5
    sltz t0, t0
    addi t4, t0, 0
    sd t4, -112(fp)
    ld t4, -112(fp)
    bne t4, zero, printCanvas_lbl14
    jal zero, printCanvas_lbl15
printCanvas_lbl14:
    # $call print_char(_const_45)
    sd a0, 0(sp)
    ld t4, -72(fp)
    addi a0, t4, 0
    jal ra, print_char
    ld a0, 0(sp)
    # _tmp2 = $arith add j _const_1
    ld t4, -152(fp)
    ld t5, -32(fp)
    add t4, t4, t5
    sd t4, -112(fp)
    # j = $copy _tmp2
    ld t4, -112(fp)
    addi t4, t4, 0
    sd t4, -152(fp)
    jal zero, printCanvas_lbl13
printCanvas_lbl15:
    # $call print_char(_const_43)
    sd a0, 0(sp)
    ld t4, -64(fp)
    addi a0, t4, 0
    jal ra, print_char
    ld a0, 0(sp)
    # $call print_char(_const_10)
    sd a0, 0(sp)
    ld t4, -40(fp)
    addi a0, t4, 0
    jal ra, print_char
    ld a0, 0(sp)
    ld t4, -24(fp)
    addi a0, t4, 0
    jal zero, printCanvas_epilogue
printCanvas_lbl2:
    # $call print_char(_const_45)
    sd a0, 0(sp)
    ld t4, -72(fp)
    addi a0, t4, 0
    jal ra, print_char
    ld a0, 0(sp)
    # _tmp3 = $arith add j _const_1
    ld t4, -152(fp)
    ld t5, -32(fp)
    add t4, t4, t5
    sd t4, -120(fp)
    # j = $copy _tmp3
    ld t4, -120(fp)
    addi t4, t4, 0
    sd t4, -152(fp)
    jal zero, printCanvas_lbl1
printCanvas_lbl3:
    # $call print_char(_const_43)
    sd a0, 0(sp)
    ld t4, -64(fp)
    addi a0, t4, 0
    jal ra, print_char
    ld a0, 0(sp)
    # $call print_char(_const_10)
    sd a0, 0(sp)
    ld t4, -40(fp)
    addi a0, t4, 0
    jal ra, print_char
    ld a0, 0(sp)
    jal zero, printCanvas_lbl4
printCanvas_lbl4:
    # _inner1 = $gfp canvas canvas::height
    addi t4, a0, 8
    sd t4, -88(fp)
    # _tmp3 = $load _inner1
    # "_tmp3", src: "_inner1"
    ld t4, -88(fp)
    ld t5, 0(t4)
    sd t5, -120(fp)
    # _tmp2 = $cmp lt i _tmp3
    ld t4, -144(fp)
    ld t5, -120(fp)
    sub t0, t4, t5
    sltz t0, t0
    addi t4, t0, 0
    sd t4, -112(fp)
    ld t4, -112(fp)
    bne t4, zero, printCanvas_lbl5
    jal zero, printCanvas_lbl6
printCanvas_lbl5:
    # j = $copy _const_0
    ld t4, -24(fp)
    addi t4, t4, 0
    sd t4, -152(fp)
    # $call print_char(_const_124)
    sd a0, 0(sp)
    ld t4, -48(fp)
    addi a0, t4, 0
    jal ra, print_char
    ld a0, 0(sp)
    jal zero, printCanvas_lbl7
printCanvas_lbl6:
    # $call print_char(_const_43)
    sd a0, 0(sp)
    ld t4, -64(fp)
    addi a0, t4, 0
    jal ra, print_char
    ld a0, 0(sp)
    # j = $copy _const_0
    ld t4, -24(fp)
    addi t4, t4, 0
    sd t4, -152(fp)
    jal zero, printCanvas_lbl13
printCanvas_lbl7:
    # _inner1 = $gfp canvas canvas::width
    addi t4, a0, 16
    sd t4, -88(fp)
    # _tmp2 = $load _inner1
    # "_tmp2", src: "_inner1"
    ld t4, -88(fp)
    ld t5, 0(t4)
    sd t5, -112(fp)
    # _tmp3 = $cmp lt j _tmp2
    ld t4, -152(fp)
    ld t5, -112(fp)
    sub t0, t4, t5
    sltz t0, t0
    addi t4, t0, 0
    sd t4, -120(fp)
    ld t4, -120(fp)
    bne t4, zero, printCanvas_lbl8
    jal zero, printCanvas_lbl9
printCanvas_lbl8:
    # _inner4 = $gfp canvas canvas::data
    addi t4, a0, 0
    sd t4, -96(fp)
    # _tmp5 = $load _inner4
    # "_tmp5", src: "_inner4"
    ld t4, -96(fp)
    ld t5, 0(t4)
    sd t5, -128(fp)
    # _inner6 = $gep _tmp5 i [true]
    # arr ptr: Virtual(13)
    ld t4, -128(fp)
    ld t0, -8(t4)
    srli t0, t0, 3
    # ptr==Virtual(13)
    ld t4, -144(fp)
    blt t4, zero, .out_of_bounds
    ld t5, -144(fp)
    ble t0, t5, .out_of_bounds
    ld t4, -144(fp)
    slli t0, t4, 3
    ld t4, -128(fp)
    add t4, t4, t0
    sd t4, -104(fp)
    # _tmp7 = $load _inner6
    # "_tmp7", src: "_inner6"
    ld t4, -104(fp)
    ld t5, 0(t4)
    sd t5, -136(fp)
    # _inner1 = $gep _tmp7 j [true]
    # arr ptr: Virtual(14)
    ld t4, -136(fp)
    ld t0, -8(t4)
    srli t0, t0, 3
    # ptr==Virtual(14)
    ld t4, -152(fp)
    blt t4, zero, .out_of_bounds
    ld t5, -152(fp)
    ble t0, t5, .out_of_bounds
    ld t4, -152(fp)
    slli t0, t4, 3
    ld t4, -136(fp)
    add t4, t4, t0
    sd t4, -88(fp)
    # _tmp3 = $load _inner1
    # "_tmp3", src: "_inner1"
    ld t4, -88(fp)
    ld t5, 0(t4)
    sd t5, -120(fp)
    ld t4, -120(fp)
    bne t4, zero, printCanvas_lbl10
    jal zero, printCanvas_lbl11
printCanvas_lbl9:
    # $call print_char(_const_124)
    sd a0, 0(sp)
    ld t4, -48(fp)
    addi a0, t4, 0
    jal ra, print_char
    ld a0, 0(sp)
    # $call print_char(_const_10)
    sd a0, 0(sp)
    ld t4, -40(fp)
    addi a0, t4, 0
    jal ra, print_char
    ld a0, 0(sp)
    # _tmp3 = $arith add i _const_1
    ld t4, -144(fp)
    ld t5, -32(fp)
    add t4, t4, t5
    sd t4, -120(fp)
    # i = $copy _tmp3
    ld t4, -120(fp)
    addi t4, t4, 0
    sd t4, -144(fp)
    jal zero, printCanvas_lbl4

printCanvas_epilogue:

    addi sp, sp, 176
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl rectangle
rectangle:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -96
    jal zero, rectangle_entry
rectangle_entry:
    # Local "_const_10" : Virtual(0)
    addi t4, zero, 0
    sd t4, -24(fp)
    # Local "_inner2" : Virtual(1)
    addi t4, zero, 0
    sd t4, -32(fp)
    # Local "_inner3" : Virtual(2)
    addi t4, zero, 0
    sd t4, -40(fp)
    # Local "_tmp1" : Virtual(3)
    addi t4, zero, 0
    sd t4, -48(fp)
    # Local "rect" : Virtual(4)
    addi t4, zero, 0
    sd t4, -56(fp)
    # _const_10 = $const 10
    li t4, 10
    sd t4, -24(fp)
    # $call print_num(_const_10)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    sd a3, 24(sp)
    ld t4, -24(fp)
    addi a0, t4, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld a3, 24(sp)
    # _tmp1 = $alloc_single shape
    li t0, 16
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    sd a3, 24(sp)
    addi a0, t0, 0
    jal ra, _cflat_alloc
    addi t4, a0, 0
    sd t4, -48(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld a3, 24(sp)
    # header: 280
    li t1, 280
    add t0, t0, t1
    ld t4, -48(fp)
    sd t0, 0(t4)
    ld t4, -48(fp)
    addi t4, t4, 8
    sd t4, -48(fp)
    # rect = $copy _tmp1
    ld t4, -48(fp)
    addi t4, t4, 0
    sd t4, -56(fp)
    # _inner2 = $gfp rect shape::x
    ld t4, -56(fp)
    addi t4, t4, 32
    sd t4, -32(fp)
    # $store _inner2 x
    ld t4, -32(fp)
    sd a0, 0(t4)
    # _inner2 = $gfp rect shape::y
    ld t4, -56(fp)
    addi t4, t4, 40
    sd t4, -32(fp)
    # $store _inner2 y
    ld t4, -32(fp)
    sd a1, 0(t4)
    # _inner2 = $gfp rect shape::h
    ld t4, -56(fp)
    addi t4, t4, 8
    sd t4, -32(fp)
    # $store _inner2 h
    ld t4, -32(fp)
    sd a2, 0(t4)
    # _inner2 = $gfp rect shape::w
    ld t4, -56(fp)
    addi t4, t4, 24
    sd t4, -32(fp)
    # $store _inner2 w
    ld t4, -32(fp)
    sd a3, 0(t4)
    # _inner3 = $gfp rect shape::draw
    ld t4, -56(fp)
    addi t4, t4, 0
    sd t4, -40(fp)
    # $store _inner3 drawRectangle
    ld t3, _drawRectangle + 0
    ld t4, -40(fp)
    sd t3, 0(t4)
    ld t4, -56(fp)
    addi a0, t4, 0
    jal zero, rectangle_epilogue

rectangle_epilogue:

    addi sp, sp, 96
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


