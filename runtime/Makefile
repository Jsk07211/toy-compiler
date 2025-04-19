OBJS = cflat_lib_riscv_gc.o
PROG = gc

%.o:%.c
	gcc -c -g -o $@ $<

$(PROG):$(OBJS)
	gcc -g -o $@ $^

clean:
	rm -rf $(OBJS) $(PROG)