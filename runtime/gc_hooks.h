#ifndef CS414_GC_HOOKS
#define CS414_GC_HOOKS

// DO NOT MODIFY THIS FILE, YOU NEED TO CALL THE FUNCTION BELOW AND THE
// AUTOGRADER WILL OVERRIDE IT TO DEBUG YOUR GARBAGE COLLECTOR.

#include <stdint.h>
#include <stdio.h>

// number of GC invocations, used for debugging
static int64_t gc_invocations;

inline void gc_finish(size_t used_heap_size_in_words) {
  fprintf(stderr, "[GC Invocation %5ld] heap space used after GC = %zu words\n", gc_invocations, used_heap_size_in_words);
}

#endif  // CS414_GC_HOOKS
