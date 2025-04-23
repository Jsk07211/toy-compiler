#!/usr/bin/env zsh

export MAX_HEAP_WORDS=$1
cargo run --bin cflat -- $2 || exit 1

echo "heap size = $1:\n"
qemu-riscv64 ./${2%.lir} 2>&1