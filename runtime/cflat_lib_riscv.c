// cflat runtime library for RISC-V without garbage collection.
// 
// Linking this runtime with a program that expects a GC (that is, a program
// that calls `_cflat_init_gc`) deliberately fails.

#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// RV64G word size in bytes.
#define WORDSIZE 8

// a dummy function so we can test the codegen without a GC
void _cflat_init_gc() {}

// prints a message to standard err and exits with a non-zero return code.
void _cflat_panic(const char *message) {
  fprintf(stderr, "%s\n", message);
  exit(1);
}

void _cflat_zero_words(void *start, int64_t num_words) {
  memset(start, 0, num_words * WORDSIZE);
}

// allocate memory; takes the number of words to allocate and returns a pointer
// to the allocated memory, which is guaranteed to be zero-initialized.
void *_cflat_alloc(size_t num_words) {
  void *p = malloc(num_words * WORDSIZE);

  printf("allocating %ld words\n", num_words);

  if (p == NULL) {
    _cflat_panic("error: out of memory.");
  }

  _cflat_zero_words(p, num_words);
  return p;
}

// print the given 64-bit integer.
int64_t print_num(int64_t n) { printf("%ld\n", n); return 0; }

// print the given character.
int64_t print_char(int64_t c) { return putc(c, stdout); }

// read a 64-bit integer from standard in.
int64_t read_num() {
  int64_t input;
  int result = scanf("%ld", &input);

  if (result == EOF || result == 0) {
    _cflat_panic("error: invalid input");
  }

  return input;
}
