	.section .data
.globl _exp2
_exp2:
    .quad exp2
.globl _getBit
_getBit:
    .quad getBit
.globl _insert
_insert:
    .quad insert
.globl _log2
_log2:
    .quad log2
.globl _main
_main:
    .quad main
.globl _mod
_mod:
    .quad mod
.globl _readAndRemove
_readAndRemove:
    .quad readAndRemove
	.section .rodata

out_of_bounds_msg:
    .asciz "out-of-bounds array access"
invalid_array_length_msg:
    .asciz "invalid allocation amount"


	.text
	.section .text
    .globl exp2
exp2:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -64
    jal zero, exp2_entry
exp2_entry:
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
    sd zero, -24(fp)
    # _const_0 = $const 0
    li t4, 0
    sd t4, -32(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -40(fp)
    # _const_2 = $const 2
    li t4, 2
    sd t4, -48(fp)
    # n = $copy _const_1
    ld t4, -40(fp)
    addi t4, t4, 0
    sd t4, -64(fp)
    jal zero, exp2_lbl1
exp2_lbl1:
    # _tmp1 = $cmp gt l _const_0
    ld t5, -32(fp)
    sub t0, a0, t5
    sgtz t0, t0
    addi t4, t0, 0
    sd t4, -56(fp)
    ld t4, -56(fp)
    bne t4, zero, exp2_lbl2
    jal zero, exp2_lbl3
exp2_lbl2:
    # _tmp1 = $arith sub l _const_1
    ld t5, -40(fp)
    sub t4, a0, t5
    sd t4, -56(fp)
    # l = $copy _tmp1
    ld t4, -56(fp)
    addi a0, t4, 0
    # _tmp1 = $arith mul n _const_2
    ld t4, -64(fp)
    ld t5, -48(fp)
    mul t4, t4, t5
    sd t4, -56(fp)
    # n = $copy _tmp1
    ld t4, -56(fp)
    addi t4, t4, 0
    sd t4, -64(fp)
    jal zero, exp2_lbl1
exp2_lbl3:
    ld t4, -64(fp)
    addi a0, t4, 0
    jal zero, exp2_epilogue

exp2_epilogue:

    addi sp, sp, 64
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl getBit
getBit:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -64
    jal zero, getBit_entry
getBit_entry:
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
    sd zero, -24(fp)
    # _const_0 = $const 0
    li t4, 0
    sd t4, -32(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -40(fp)
    # _const_2 = $const 2
    li t4, 2
    sd t4, -48(fp)
    jal zero, getBit_lbl1
getBit_lbl1:
    # _tmp1 = $cmp gt bit _const_1
    ld t5, -40(fp)
    sub t0, a1, t5
    sgtz t0, t0
    addi t4, t0, 0
    sd t4, -56(fp)
    ld t4, -56(fp)
    bne t4, zero, getBit_lbl2
    jal zero, getBit_lbl3
getBit_lbl2:
    # _tmp1 = $arith div n _const_2
    ld t5, -48(fp)
    div t4, a0, t5
    sd t4, -56(fp)
    ld t4, -48(fp)
    seqz t0, t4
    ld t4, -56(fp)
    add t4, t4, t0
    sd t4, -56(fp)
    # n = $copy _tmp1
    ld t4, -56(fp)
    addi a0, t4, 0
    # _tmp1 = $arith sub bit _const_1
    ld t5, -40(fp)
    sub t4, a1, t5
    sd t4, -56(fp)
    # bit = $copy _tmp1
    ld t4, -56(fp)
    addi a1, t4, 0
    jal zero, getBit_lbl1
getBit_lbl3:
    # _tmp1 = $arith div n _const_2
    ld t5, -48(fp)
    div t4, a0, t5
    sd t4, -56(fp)
    ld t4, -48(fp)
    seqz t0, t4
    ld t4, -56(fp)
    add t4, t4, t0
    sd t4, -56(fp)
    # _tmp2 = $arith mul _tmp1 _const_2
    ld t4, -56(fp)
    ld t5, -48(fp)
    mul t4, t4, t5
    sd t4, -64(fp)
    # _tmp1 = $arith sub n _tmp2
    ld t5, -64(fp)
    sub t4, a0, t5
    sd t4, -56(fp)
    # _tmp2 = $cmp ne _tmp1 _const_0
    ld t4, -56(fp)
    ld t5, -32(fp)
    sub t0, t4, t5
    snez t0, t0
    addi t4, t0, 0
    sd t4, -64(fp)
    ld t4, -64(fp)
    addi a0, t4, 0
    jal zero, getBit_epilogue

getBit_epilogue:

    addi sp, sp, 64
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl insert
insert:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -192
    jal zero, insert_entry
insert_entry:
    sd a0, -32(fp)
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
    sd zero, -40(fp)
    addi t4, zero, 0
    sd t4, -104(fp)
    addi t4, zero, 0
    sd t4, -112(fp)
    addi t4, zero, 0
    sd t4, -120(fp)
    addi t4, zero, 0
    sd t4, -128(fp)
    addi t4, zero, 0
    sd t4, -136(fp)
    sd zero, -48(fp)
    sd zero, -56(fp)
    li t3, 4
    sd t3, -24(fp)
    # _const_0 = $const 0
    li t4, 0
    sd t4, -64(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -72(fp)
    # _const_99 = $const 99
    li t4, 99
    sd t4, -80(fp)
    # _inner1 = $gfp h tree::root
    ld t1, -32(fp)
    addi t4, t1, 0
    sd t4, -88(fp)
    # _tmp2 = $load _inner1
    ld t4, -88(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # _tmp3 = $cmp eq _tmp2 __NULL
    ld t0, -40(fp)
    sub t0, t0, zero
    seqz t0, t0
    addi t4, t0, 0
    sd t4, -104(fp)
    ld t4, -104(fp)
    bne t4, zero, insert_lbl1
    jal zero, insert_lbl2
insert_lbl1:
    # _tmp3 = $cmp ne k _const_0
    ld t5, -64(fp)
    sub t0, a1, t5
    snez t0, t0
    addi t4, t0, 0
    sd t4, -104(fp)
    ld t4, -104(fp)
    bne t4, zero, insert_lbl4
    jal zero, insert_lbl5
insert_lbl10:
    # _inner1 = $gfp node node::right
    ld t1, -48(fp)
    addi t4, t1, 16
    sd t4, -88(fp)
    # _tmp2 = $load _inner1
    ld t4, -88(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # _tmp5 = $cmp eq _tmp2 __NULL
    ld t0, -40(fp)
    sub t0, t0, zero
    seqz t0, t0
    addi t4, t0, 0
    sd t4, -112(fp)
    ld t4, -112(fp)
    bne t4, zero, insert_lbl13
    jal zero, insert_lbl14
insert_lbl11:
    # _inner1 = $gfp node node::left
    ld t1, -48(fp)
    addi t4, t1, 0
    sd t4, -88(fp)
    # _tmp2 = $load _inner1
    ld t4, -88(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # _tmp5 = $cmp eq _tmp2 __NULL
    ld t0, -40(fp)
    sub t0, t0, zero
    seqz t0, t0
    addi t4, t0, 0
    sd t4, -112(fp)
    ld t4, -112(fp)
    bne t4, zero, insert_lbl16
    jal zero, insert_lbl17
insert_lbl12:
    # _tmp5 = $arith sub depth _const_1
    ld t4, -128(fp)
    ld t5, -72(fp)
    sub t4, t4, t5
    sd t4, -112(fp)
    # depth = $copy _tmp5
    ld t4, -112(fp)
    addi t4, t4, 0
    sd t4, -128(fp)
    jal zero, insert_lbl7
insert_lbl13:
    # _tmp2 = $alloc_single node
    li t0, 5
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    addi a0, t0, 0
    jal ra, _cflat_alloc
    sd a0, -40(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    li t0, 1808
    ld t5, -40(fp)
    sd t5, -144(fp)
    ld t4, -144(fp)
    sd t0, 0(t4)
    ld t0, -40(fp)
    addi t0, t0, 8
    sd t0, -40(fp)
    # _inner1 = $gfp node node::right
    ld t1, -48(fp)
    addi t4, t1, 16
    sd t4, -88(fp)
    # $store _inner1 _tmp2
    ld t3, -40(fp)
    ld t4, -88(fp)
    sd t3, 0(t4)
    # _inner1 = $gfp node node::right
    ld t1, -48(fp)
    addi t4, t1, 16
    sd t4, -88(fp)
    # _tmp2 = $load _inner1
    ld t4, -88(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # _inner1 = $gfp _tmp2 node::parent
    ld t1, -40(fp)
    addi t4, t1, 8
    sd t4, -88(fp)
    # $store _inner1 node
    ld t3, -48(fp)
    ld t4, -88(fp)
    sd t3, 0(t4)
    jal zero, insert_lbl15
insert_lbl14:
    jal zero, insert_lbl15
insert_lbl15:
    # _inner1 = $gfp node node::right
    ld t1, -48(fp)
    addi t4, t1, 16
    sd t4, -88(fp)
    # _tmp2 = $load _inner1
    ld t4, -88(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # node = $copy _tmp2
    ld t3, -40(fp)
    sd t3, -48(fp)
    jal zero, insert_lbl12
insert_lbl16:
    # _tmp2 = $alloc_single node
    li t0, 5
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    addi a0, t0, 0
    jal ra, _cflat_alloc
    sd a0, -40(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    li t0, 1808
    ld t5, -40(fp)
    sd t5, -152(fp)
    ld t4, -152(fp)
    sd t0, 0(t4)
    ld t0, -40(fp)
    addi t0, t0, 8
    sd t0, -40(fp)
    # _inner1 = $gfp node node::left
    ld t1, -48(fp)
    addi t4, t1, 0
    sd t4, -88(fp)
    # $store _inner1 _tmp2
    ld t3, -40(fp)
    ld t4, -88(fp)
    sd t3, 0(t4)
    # _inner1 = $gfp node node::left
    ld t1, -48(fp)
    addi t4, t1, 0
    sd t4, -88(fp)
    # _tmp2 = $load _inner1
    ld t4, -88(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # _inner1 = $gfp _tmp2 node::parent
    ld t1, -40(fp)
    addi t4, t1, 8
    sd t4, -88(fp)
    # $store _inner1 node
    ld t3, -48(fp)
    ld t4, -88(fp)
    sd t3, 0(t4)
    jal zero, insert_lbl18
insert_lbl17:
    jal zero, insert_lbl18
insert_lbl18:
    # _inner1 = $gfp node node::left
    ld t1, -48(fp)
    addi t4, t1, 0
    sd t4, -88(fp)
    # _tmp2 = $load _inner1
    ld t4, -88(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # node = $copy _tmp2
    ld t3, -40(fp)
    sd t3, -48(fp)
    jal zero, insert_lbl12
insert_lbl2:
    jal zero, insert_lbl3
insert_lbl3:
    # next = $copy k
    addi t4, a1, 0
    sd t4, -136(fp)
    # _tmp3 = $call log2(next)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    ld t4, -136(fp)
    addi a0, t4, 0
    jal ra, log2
    addi t4, a0, 0
    sd t4, -104(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    # depth = $copy _tmp3
    ld t4, -104(fp)
    addi t4, t4, 0
    sd t4, -128(fp)
    # _tmp3 = $call exp2(depth)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    ld t4, -128(fp)
    addi a0, t4, 0
    jal ra, exp2
    addi t4, a0, 0
    sd t4, -104(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    # _tmp5 = $arith sub next _tmp3
    ld t4, -136(fp)
    ld t5, -104(fp)
    sub t4, t4, t5
    sd t4, -112(fp)
    # bits = $copy _tmp5
    ld t4, -112(fp)
    addi t4, t4, 0
    sd t4, -120(fp)
    # _inner1 = $gfp h tree::root
    ld t1, -32(fp)
    addi t4, t1, 0
    sd t4, -88(fp)
    # _tmp2 = $load _inner1
    ld t4, -88(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # node = $copy _tmp2
    ld t3, -40(fp)
    sd t3, -48(fp)
    jal zero, insert_lbl7
insert_lbl4:
    # $call print_num(_const_99)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    ld t4, -80(fp)
    addi a0, t4, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    # _inner1 = $gfp h tree::root
    ld t1, -32(fp)
    addi t4, t1, 0
    sd t4, -88(fp)
    # _tmp2 = $load _inner1
    ld t4, -88(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # _inner4 = $gfp _tmp2 node::value
    ld t1, -40(fp)
    addi t4, t1, 24
    sd t4, -96(fp)
    # _tmp3 = $load _inner4
    ld t4, -96(fp)
    ld t5, 0(t4)
    sd t5, -104(fp)
    # k = $copy _tmp3
    ld t4, -104(fp)
    addi a1, t4, 0
    jal zero, insert_lbl6
insert_lbl5:
    jal zero, insert_lbl6
insert_lbl6:
    # _tmp2 = $alloc_single node
    li t0, 5
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    addi a0, t0, 0
    jal ra, _cflat_alloc
    sd a0, -40(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    li t0, 1808
    ld t5, -40(fp)
    sd t5, -160(fp)
    ld t4, -160(fp)
    sd t0, 0(t4)
    ld t0, -40(fp)
    addi t0, t0, 8
    sd t0, -40(fp)
    # _inner1 = $gfp h tree::root
    ld t1, -32(fp)
    addi t4, t1, 0
    sd t4, -88(fp)
    # $store _inner1 _tmp2
    ld t3, -40(fp)
    ld t4, -88(fp)
    sd t3, 0(t4)
    # _inner1 = $gfp h tree::root
    ld t1, -32(fp)
    addi t4, t1, 0
    sd t4, -88(fp)
    # _tmp2 = $load _inner1
    ld t4, -88(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # _inner4 = $gfp _tmp2 node::value
    ld t1, -40(fp)
    addi t4, t1, 24
    sd t4, -96(fp)
    # $store _inner4 v
    ld t4, -96(fp)
    sd a2, 0(t4)
    # _inner4 = $gfp h tree::size
    ld t1, -32(fp)
    addi t4, t1, 8
    sd t4, -96(fp)
    # $store _inner4 _const_1
    ld t4, -96(fp)
    ld t5, -72(fp)
    sd t5, 0(t4)
    ld t4, -64(fp)
    addi a0, t4, 0
    jal zero, insert_epilogue
insert_lbl7:
    # _tmp5 = $cmp gt depth _const_0
    ld t4, -128(fp)
    ld t5, -64(fp)
    sub t0, t4, t5
    sgtz t0, t0
    addi t4, t0, 0
    sd t4, -112(fp)
    ld t4, -112(fp)
    bne t4, zero, insert_lbl8
    jal zero, insert_lbl9
insert_lbl8:
    # _tmp5 = $call getBit(bits, depth)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    ld t4, -120(fp)
    addi a0, t4, 0
    ld t4, -128(fp)
    addi a1, t4, 0
    jal ra, getBit
    addi t4, a0, 0
    sd t4, -112(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    # $call print_num(_tmp5)
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    ld t4, -112(fp)
    addi a0, t4, 0
    jal ra, print_num
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld t4, -112(fp)
    bne t4, zero, insert_lbl10
    jal zero, insert_lbl11
insert_lbl9:
    # _inner4 = $gfp node node::value
    ld t1, -48(fp)
    addi t4, t1, 24
    sd t4, -96(fp)
    # $store _inner4 v
    ld t4, -96(fp)
    sd a2, 0(t4)
    ld t4, -64(fp)
    addi a0, t4, 0
    jal zero, insert_epilogue

insert_epilogue:

    addi sp, sp, 192
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl log2
log2:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -64
    jal zero, log2_entry
log2_entry:
    addi t4, zero, 0
    sd t4, -32(fp)
    addi t4, zero, 0
    sd t4, -40(fp)
    addi t4, zero, 0
    sd t4, -48(fp)
    addi t4, zero, 0
    sd t4, -56(fp)
    sd zero, -24(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -32(fp)
    # _const_2 = $const 2
    li t4, 2
    sd t4, -40(fp)
    jal zero, log2_lbl1
log2_lbl1:
    # _tmp1 = $cmp gt n _const_1
    ld t5, -32(fp)
    sub t0, a0, t5
    sgtz t0, t0
    addi t4, t0, 0
    sd t4, -48(fp)
    ld t4, -48(fp)
    bne t4, zero, log2_lbl2
    jal zero, log2_lbl3
log2_lbl2:
    # _tmp1 = $arith add l _const_1
    ld t4, -56(fp)
    ld t5, -32(fp)
    add t4, t4, t5
    sd t4, -48(fp)
    # l = $copy _tmp1
    ld t4, -48(fp)
    addi t4, t4, 0
    sd t4, -56(fp)
    # _tmp1 = $arith div n _const_2
    ld t5, -40(fp)
    div t4, a0, t5
    sd t4, -48(fp)
    ld t4, -40(fp)
    seqz t0, t4
    ld t4, -48(fp)
    add t4, t4, t0
    sd t4, -48(fp)
    # n = $copy _tmp1
    ld t4, -48(fp)
    addi a0, t4, 0
    jal zero, log2_lbl1
log2_lbl3:
    ld t4, -56(fp)
    addi a0, t4, 0
    jal zero, log2_epilogue

log2_epilogue:

    addi sp, sp, 64
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl main
main:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -112
    jal zero, main_entry
main_entry:
    addi t4, zero, 0
    sd t4, -48(fp)
    addi t4, zero, 0
    sd t4, -56(fp)
    addi t4, zero, 0
    sd t4, -64(fp)
    addi t4, zero, 0
    sd t4, -72(fp)
    sd zero, -32(fp)
    addi t4, zero, 0
    sd t4, -80(fp)
    addi t4, zero, 0
    sd t4, -88(fp)
    sd zero, -40(fp)
    addi t4, zero, 0
    sd t4, -96(fp)
    li t3, 2
    sd t3, -24(fp)
    jal ra, _cflat_init_gc
    # _const_0 = $const 0
    li t4, 0
    sd t4, -48(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -56(fp)
    # _const_8 = $const 8
    li t4, 8
    sd t4, -72(fp)
    # _const_4 = $const 4
    li t4, 4
    sd t4, -64(fp)
    # _tmp1 = $alloc_single tree
    li t0, 3
    addi a0, t0, 0
    jal ra, _cflat_alloc
    sd a0, -32(fp)
    li t0, 264
    ld t5, -32(fp)
    sd t5, -104(fp)
    ld t4, -104(fp)
    sd t0, 0(t4)
    ld t0, -32(fp)
    addi t0, t0, 8
    sd t0, -32(fp)
    # h = $copy _tmp1
    ld t3, -32(fp)
    sd t3, -40(fp)
    jal zero, main_lbl1
main_lbl1:
    # _tmp2 = $cmp lt i _const_4
    ld t4, -96(fp)
    ld t5, -64(fp)
    sub t0, t4, t5
    sltz t0, t0
    addi t4, t0, 0
    sd t4, -80(fp)
    ld t4, -80(fp)
    bne t4, zero, main_lbl2
    jal zero, main_lbl3
main_lbl10:
    # _tmp2 = $cmp gt i _const_4
    ld t4, -96(fp)
    ld t5, -64(fp)
    sub t0, t4, t5
    sgtz t0, t0
    addi t4, t0, 0
    sd t4, -80(fp)
    ld t4, -80(fp)
    bne t4, zero, main_lbl11
    jal zero, main_lbl12
main_lbl11:
    # _tmp2 = $arith sub i _const_4
    ld t4, -96(fp)
    ld t5, -64(fp)
    sub t4, t4, t5
    sd t4, -80(fp)
    # _tmp3 = $call readAndRemove(h, _tmp2)
    ld a0, -40(fp)
    ld t4, -80(fp)
    addi a1, t4, 0
    jal ra, readAndRemove
    addi t4, a0, 0
    sd t4, -88(fp)
    # $call print_num(_tmp3)
    ld t4, -88(fp)
    addi a0, t4, 0
    jal ra, print_num
    # _tmp3 = $arith sub i _const_1
    ld t4, -96(fp)
    ld t5, -56(fp)
    sub t4, t4, t5
    sd t4, -88(fp)
    # i = $copy _tmp3
    ld t4, -88(fp)
    addi t4, t4, 0
    sd t4, -96(fp)
    jal zero, main_lbl10
main_lbl12:
    ld t4, -48(fp)
    addi a0, t4, 0
    jal zero, main_epilogue
main_lbl2:
    # _tmp2 = $arith mul i i
    ld t4, -96(fp)
    ld t5, -96(fp)
    mul t4, t4, t5
    sd t4, -80(fp)
    # $call insert(h, i, _tmp2)
    ld a0, -40(fp)
    ld t4, -96(fp)
    addi a1, t4, 0
    ld t4, -80(fp)
    addi a2, t4, 0
    jal ra, insert
    # _tmp2 = $arith add i _const_1
    ld t4, -96(fp)
    ld t5, -56(fp)
    add t4, t4, t5
    sd t4, -80(fp)
    # i = $copy _tmp2
    ld t4, -80(fp)
    addi t4, t4, 0
    sd t4, -96(fp)
    jal zero, main_lbl1
main_lbl3:
    # _tmp2 = $arith sub i _const_1
    ld t4, -96(fp)
    ld t5, -56(fp)
    sub t4, t4, t5
    sd t4, -80(fp)
    # i = $copy _tmp2
    ld t4, -80(fp)
    addi t4, t4, 0
    sd t4, -96(fp)
    jal zero, main_lbl4
main_lbl4:
    # _tmp2 = $cmp gt i _const_0
    ld t4, -96(fp)
    ld t5, -48(fp)
    sub t0, t4, t5
    sgtz t0, t0
    addi t4, t0, 0
    sd t4, -80(fp)
    ld t4, -80(fp)
    bne t4, zero, main_lbl5
    jal zero, main_lbl6
main_lbl5:
    # _tmp2 = $call readAndRemove(h, i)
    ld a0, -40(fp)
    ld t4, -96(fp)
    addi a1, t4, 0
    jal ra, readAndRemove
    addi t4, a0, 0
    sd t4, -80(fp)
    # $call print_num(_tmp2)
    ld t4, -80(fp)
    addi a0, t4, 0
    jal ra, print_num
    # _tmp2 = $arith sub i _const_1
    ld t4, -96(fp)
    ld t5, -56(fp)
    sub t4, t4, t5
    sd t4, -80(fp)
    # i = $copy _tmp2
    ld t4, -80(fp)
    addi t4, t4, 0
    sd t4, -96(fp)
    jal zero, main_lbl4
main_lbl6:
    # i = $copy _const_4
    ld t4, -64(fp)
    addi t4, t4, 0
    sd t4, -96(fp)
    jal zero, main_lbl7
main_lbl7:
    # _tmp2 = $cmp lt i _const_8
    ld t4, -96(fp)
    ld t5, -72(fp)
    sub t0, t4, t5
    sltz t0, t0
    addi t4, t0, 0
    sd t4, -80(fp)
    ld t4, -80(fp)
    bne t4, zero, main_lbl8
    jal zero, main_lbl9
main_lbl8:
    # _tmp2 = $arith mul i i
    ld t4, -96(fp)
    ld t5, -96(fp)
    mul t4, t4, t5
    sd t4, -80(fp)
    # _tmp3 = $arith sub i _const_4
    ld t4, -96(fp)
    ld t5, -64(fp)
    sub t4, t4, t5
    sd t4, -88(fp)
    # $call insert(h, _tmp3, _tmp2)
    ld a0, -40(fp)
    ld t4, -88(fp)
    addi a1, t4, 0
    ld t4, -80(fp)
    addi a2, t4, 0
    jal ra, insert
    # _tmp2 = $arith add i _const_1
    ld t4, -96(fp)
    ld t5, -56(fp)
    add t4, t4, t5
    sd t4, -80(fp)
    # i = $copy _tmp2
    ld t4, -80(fp)
    addi t4, t4, 0
    sd t4, -96(fp)
    jal zero, main_lbl7
main_lbl9:
    # _tmp2 = $arith sub i _const_1
    ld t4, -96(fp)
    ld t5, -56(fp)
    sub t4, t4, t5
    sd t4, -80(fp)
    # i = $copy _tmp2
    ld t4, -80(fp)
    addi t4, t4, 0
    sd t4, -96(fp)
    jal zero, main_lbl10

main_epilogue:

    addi sp, sp, 112
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl mod
mod:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -48
    jal zero, mod_entry
mod_entry:
    addi t4, zero, 0
    sd t4, -32(fp)
    addi t4, zero, 0
    sd t4, -40(fp)
    sd zero, -24(fp)
    # _tmp1 = $arith div a b
    div t4, a0, a1
    sd t4, -32(fp)
    seqz t0, a1
    ld t4, -32(fp)
    add t4, t4, t0
    sd t4, -32(fp)
    # _tmp2 = $arith mul _tmp1 b
    ld t4, -32(fp)
    mul t4, t4, a1
    sd t4, -40(fp)
    # _tmp1 = $arith sub a _tmp2
    ld t5, -40(fp)
    sub t4, a0, t5
    sd t4, -32(fp)
    ld t4, -32(fp)
    addi a0, t4, 0
    jal zero, mod_epilogue

mod_epilogue:

    addi sp, sp, 48
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra

    .globl readAndRemove
readAndRemove:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -144
    jal zero, readAndRemove_entry
readAndRemove_entry:
    sd a0, -32(fp)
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
    sd zero, -40(fp)
    addi t4, zero, 0
    sd t4, -104(fp)
    addi t4, zero, 0
    sd t4, -112(fp)
    sd zero, -48(fp)
    addi t4, zero, 0
    sd t4, -120(fp)
    li t3, 3
    sd t3, -24(fp)
    # _const_0 = $const 0
    li t4, 0
    sd t4, -56(fp)
    # _const_1 = $const 1
    li t4, 1
    sd t4, -64(fp)
    # _tmp1 = $call log2(i)
    sd a0, 0(sp)
    sd a1, 8(sp)
    addi a0, a1, 0
    jal ra, log2
    addi t4, a0, 0
    sd t4, -88(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    # depth = $copy _tmp1
    ld t4, -88(fp)
    addi t4, t4, 0
    sd t4, -112(fp)
    # _tmp1 = $call exp2(depth)
    sd a0, 0(sp)
    sd a1, 8(sp)
    ld t4, -112(fp)
    addi a0, t4, 0
    jal ra, exp2
    addi t4, a0, 0
    sd t4, -88(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    # _tmp2 = $arith sub i _tmp1
    ld t5, -88(fp)
    sub t4, a1, t5
    sd t4, -96(fp)
    # bits = $copy _tmp2
    ld t4, -96(fp)
    addi t4, t4, 0
    sd t4, -104(fp)
    # _inner3 = $gfp h tree::root
    ld t1, -32(fp)
    addi t4, t1, 0
    sd t4, -72(fp)
    # _tmp4 = $load _inner3
    ld t4, -72(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # last = $copy _tmp4
    ld t3, -40(fp)
    sd t3, -48(fp)
    jal zero, readAndRemove_lbl1
readAndRemove_lbl1:
    # _tmp2 = $cmp gt depth _const_0
    ld t4, -112(fp)
    ld t5, -56(fp)
    sub t0, t4, t5
    sgtz t0, t0
    addi t4, t0, 0
    sd t4, -96(fp)
    ld t4, -96(fp)
    bne t4, zero, readAndRemove_lbl2
    jal zero, readAndRemove_lbl3
readAndRemove_lbl10:
    # _inner3 = $gfp last node::parent
    ld t1, -48(fp)
    addi t4, t1, 8
    sd t4, -72(fp)
    # _tmp4 = $load _inner3
    ld t4, -72(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # _inner3 = $gfp _tmp4 node::left
    ld t1, -40(fp)
    addi t4, t1, 0
    sd t4, -72(fp)
    # $store _inner3 __NULL
    ld t4, -72(fp)
    sd zero, 0(t4)
    jal zero, readAndRemove_lbl12
readAndRemove_lbl11:
    # _inner3 = $gfp last node::parent
    ld t1, -48(fp)
    addi t4, t1, 8
    sd t4, -72(fp)
    # _tmp4 = $load _inner3
    ld t4, -72(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # _inner3 = $gfp _tmp4 node::right
    ld t1, -40(fp)
    addi t4, t1, 16
    sd t4, -72(fp)
    # $store _inner3 __NULL
    ld t4, -72(fp)
    sd zero, 0(t4)
    jal zero, readAndRemove_lbl12
readAndRemove_lbl12:
    # _inner5 = $gfp last node::value
    ld t1, -48(fp)
    addi t4, t1, 24
    sd t4, -80(fp)
    # _tmp2 = $load _inner5
    ld t4, -80(fp)
    ld t5, 0(t4)
    sd t5, -96(fp)
    ld t4, -96(fp)
    addi a0, t4, 0
    jal zero, readAndRemove_epilogue
readAndRemove_lbl2:
    # _tmp2 = $call getBit(bits, depth)
    sd a0, 0(sp)
    sd a1, 8(sp)
    ld t4, -104(fp)
    addi a0, t4, 0
    ld t4, -112(fp)
    addi a1, t4, 0
    jal ra, getBit
    addi t4, a0, 0
    sd t4, -96(fp)
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld t4, -96(fp)
    bne t4, zero, readAndRemove_lbl4
    jal zero, readAndRemove_lbl5
readAndRemove_lbl3:
    # _inner3 = $gfp h tree::root
    ld t1, -32(fp)
    addi t4, t1, 0
    sd t4, -72(fp)
    # _tmp4 = $load _inner3
    ld t4, -72(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # _tmp2 = $cmp eq last _tmp4
    ld t0, -48(fp)
    ld t1, -40(fp)
    sub t0, t0, t1
    seqz t0, t0
    addi t4, t0, 0
    sd t4, -96(fp)
    ld t4, -96(fp)
    bne t4, zero, readAndRemove_lbl7
    jal zero, readAndRemove_lbl8
readAndRemove_lbl4:
    # _inner3 = $gfp last node::right
    ld t1, -48(fp)
    addi t4, t1, 16
    sd t4, -72(fp)
    # _tmp4 = $load _inner3
    ld t4, -72(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # last = $copy _tmp4
    ld t3, -40(fp)
    sd t3, -48(fp)
    jal zero, readAndRemove_lbl6
readAndRemove_lbl5:
    # _inner3 = $gfp last node::left
    ld t1, -48(fp)
    addi t4, t1, 0
    sd t4, -72(fp)
    # _tmp4 = $load _inner3
    ld t4, -72(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # last = $copy _tmp4
    ld t3, -40(fp)
    sd t3, -48(fp)
    jal zero, readAndRemove_lbl6
readAndRemove_lbl6:
    # _tmp2 = $arith sub depth _const_1
    ld t4, -112(fp)
    ld t5, -64(fp)
    sub t4, t4, t5
    sd t4, -96(fp)
    # depth = $copy _tmp2
    ld t4, -96(fp)
    addi t4, t4, 0
    sd t4, -112(fp)
    jal zero, readAndRemove_lbl1
readAndRemove_lbl7:
    # _inner3 = $gfp h tree::root
    ld t1, -32(fp)
    addi t4, t1, 0
    sd t4, -72(fp)
    # $store _inner3 __NULL
    ld t4, -72(fp)
    sd zero, 0(t4)
    # _inner5 = $gfp last node::value
    ld t1, -48(fp)
    addi t4, t1, 24
    sd t4, -80(fp)
    # _tmp2 = $load _inner5
    ld t4, -80(fp)
    ld t5, 0(t4)
    sd t5, -96(fp)
    ld t4, -96(fp)
    addi a0, t4, 0
    jal zero, readAndRemove_epilogue
readAndRemove_lbl8:
    jal zero, readAndRemove_lbl9
readAndRemove_lbl9:
    # _inner3 = $gfp last node::parent
    ld t1, -48(fp)
    addi t4, t1, 8
    sd t4, -72(fp)
    # _tmp4 = $load _inner3
    ld t4, -72(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # _inner3 = $gfp _tmp4 node::left
    ld t1, -40(fp)
    addi t4, t1, 0
    sd t4, -72(fp)
    # _tmp4 = $load _inner3
    ld t4, -72(fp)
    ld t3, 0(t4)
    sd t3, -40(fp)
    # _tmp2 = $cmp eq _tmp4 last
    ld t0, -40(fp)
    ld t1, -48(fp)
    sub t0, t0, t1
    seqz t0, t0
    addi t4, t0, 0
    sd t4, -96(fp)
    ld t4, -96(fp)
    bne t4, zero, readAndRemove_lbl10
    jal zero, readAndRemove_lbl11

readAndRemove_epilogue:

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


