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
#include "gc_hooks.h"

static bool debug = false;

// This function is defined in "gc_hooks.h", the autograder will replace it for
// testing.
inline void gc_finish(size_t used_heap_size_in_words);

// RV64G word size in bytes.
#define WORDSIZE 8

// Object headers.  The definition below is not pretty but we have to use it
// because C does not allow us to have non-scalar types assigned to specific
// bits.
typedef union
{
  struct
  {
    // The next two fields are valid for both arrays and objects
    bool is_forward_ptr : 1;
    bool is_array : 1;
    // The rest of this case is valid for arrays
    bool are_elements_ptrs : 1;
    size_t length : 61;
  };
  // This case is valid for objects
  struct
  {
    // This corresponds to the forwarding pointer and array flags. Do not use!
    int do_not_use : 2;
    size_t n_fields : 6;
    // bitvector indicating whether the corresponding field is a pointer.
    uint64_t field_ptr_bitset : 56;
  };
} header_t;

// Stack frame pointer info header
typedef struct
{
  // this field holds the number of words used for storing pointer information
  // for this stack frame.
  uint64_t n_pointers;
} frame_info_header_t;

// frame pointer of `_start` (the caller of main).  This is used as a sentinel
// value to detect the end of the call stack.  It is set up by `_cflat_init_gc`.
static uintptr_t *base_frame_ptr;

// heap size in words
static size_t heap_size;

// the two semi-spaces of the heap.
static uintptr_t *from_space;
static uintptr_t *to_space;

// The tip of the space from which we are allocating (from space during normal
// allocation, to space during GC).
static uintptr_t *bump_ptr;

// whether to dump the reachable memory as a graph before and after each GC
// invocation.  used only for debugging.
const bool should_dump_memory = false;

// prints a message to standard err and exits with a non-zero return code.
void _cflat_panic(const char *message)
{
  fprintf(stderr, "%s\n", message);
  exit(1);
}

void _cflat_zero_words(void *start, int64_t num_words)
{
  memset(start, 0, num_words * WORDSIZE);
}

// initialize the heap; reads the heap size from an environment variable, and
// allocates the heap accordingly.
//
// This function must be called by `main` in CFlat.
void _cflat_init_gc()
{
  assert(from_space == NULL);
  assert(to_space == NULL);
  assert(base_frame_ptr == NULL);

  base_frame_ptr = ((uintptr_t ***)__builtin_frame_address(0))[-2][-2];

  char const *heap_size_str = getenv("MAX_HEAP_WORDS");
  if (!heap_size_str)
  {
    _cflat_panic("The MAX_HEAP_WORDS environment variable is not initialized.");
  }
  char *end = NULL;
  heap_size = strtoull(heap_size_str, &end, 10);
  if (*end != '\0' || heap_size == 0 || heap_size % 2 == 1)
  {
    _cflat_panic("MAX_HEAP_WORDS contains an invalid value.  It should contain "
                 "a positive even number with no trailing space.");
  }

  from_space = malloc(heap_size * WORDSIZE);
  to_space = from_space + heap_size / 2;
  bump_ptr = from_space;
}

// Get the size of the given object in words.
//
// Arguments:
//
// - header_ptr: A pointer to the header of the object.
static size_t size_of(header_t *header)
{
  assert(!header->is_forward_ptr && "cannot move a forward pointer");

  int size = 1;
  size += header->is_array ? header->length : header->n_fields;

  return size;
}

// Move given object to the to space and replace its header with a forwarding
// pointer.  Do not do anything if this object is already moved.
//
// Arguments:
//
// - header_ptr: A pointer to the header of the object.
//
// Return:
// - a pointer to the new location of the moved object.  This pointer
//   points to the DATA, not the header.
// - if given pointer does not point to the heap (e.g., it is
//   derived from a function pointer or nil), move just returns the pointer to
//   the next word in the memory.
static uintptr_t *move(header_t *header_ptr)
{
  uintptr_t *smaller = to_space < from_space ? to_space : from_space;
  if (header_ptr < smaller || header_ptr >= smaller + heap_size) {
    return header_ptr + 1;
  }

  if (!header_ptr->is_forward_ptr)
  {
    size_t size = size_of(header_ptr);

    // Copy object to to_space
    uintptr_t *data = bump_ptr + 1;
    for (int i = 0; i < size; i++)
    {
      bump_ptr[i] = ((uintptr_t *)header_ptr)[i];
    }

    // Copy address of new header to old header
    *(uintptr_t *)header_ptr = (uintptr_t)data;

    // // Move given object to to_space
    // memcpy(bump_ptr, header_ptr, size * WORDSIZE);

    // // Replace header with forwarding pointer
    // uintptr_t data = bump_ptr + 1;
    // memcpy(header_ptr, &data, WORDSIZE);

    bump_ptr += size;

    // Set forward flag
    header_ptr->is_forward_ptr = true;

    return data;
  }
  else
  {
    // Get address
    int mask = ~(0b1);
    uintptr_t loc = *(uintptr_t *)header_ptr;

    return loc & mask;
  }
}

// scans the fields of the given object, and moves them to the to-space.
void scan_obj(header_t *header_ptr)
{
  assert(!header_ptr->is_forward_ptr &&
         "an object in the gray set cannot be a forward pointer");
  assert(!header_ptr->is_array && "scan_obj cannot be called on arrays");

  for (int i = 1; i <= header_ptr->n_fields; i++)
  {
    if (header_ptr->field_ptr_bitset & (0b1 << i))
    {
      // Add new reachable block to to_space
      header_t **slot = (header_t **)(header_ptr + i);

      if (*slot)
      {
        header_t *header = &(*slot)[-1];
        *slot = (header_t *)move(header);
        assert(*slot != NULL);
      }
    }
  }
}

// scans the elements of the given array, and moves them to the to-space.
void scan_array(header_t *header_ptr)
{
  assert(!header_ptr->is_forward_ptr &&
         "an value in the gray set cannot be a forward pointer");
  assert(header_ptr->is_array && "scan_array cannot be called on a singleton");

  if (header_ptr->are_elements_ptrs)
  {
    for (int i = 1; i <= header_ptr->length; i++)
    {
      // Add new reachable block to to_space
      header_t **slot = (header_t **)(header_ptr + i);

      if (*slot)
      {
        header_t *header = &(*slot)[-1];
        *slot = (header_t *)move(header);
      }
    }
  }
}

// the entry point for the garbage collector.  It takes the frame pointer of the
// caller of `alloc` as an argument.
//
// it updates `from_space`, `to_space`, and `bump_ptr`; which the caller can
// check to see if the available memory after garbage collection.
void gc(uintptr_t *curr_frame_ptr)
{
  bump_ptr = to_space;

  uintptr_t *const tip_of_stack = curr_frame_ptr;

  int iter = 0;

  while (base_frame_ptr != curr_frame_ptr)
  {
    // FIXME: I think this is where the prev fp is stored?
    if (debug)
    {
      printf("\n--ITERATION %d--\n", iter);
      iter++;
      printf("_start: %x\n", base_frame_ptr);
      printf("CURR_FP: %x\n", curr_frame_ptr);
      printf("PREV_FP: %x\n", curr_frame_ptr[-2]);
    }

    uintptr_t n_ptrs = curr_frame_ptr[-3];

    if (debug)
    {
      printf("n_ptrs: %d\n", n_ptrs);
    }

    for (int i = 0; i < n_ptrs; i++)
    {
      // Slot is a ptr to a ptr
      header_t **slot = (header_t **)curr_frame_ptr - 4 - i;

      if (*slot)
      {
        // For sample test case, they all point to the same thing on the heap
        // How come the header doesn't get updated??? It's not saving that
        // it's a forwarding pointer??
        header_t *header = &(*slot)[-1];
        header_t *other = &(*slot)[-1];

        if (debug)
        {
          printf("\n--BEFORE MOVE--\n");
          printf("i: %d\n", i);
          printf("bump_ptr: %x\n", bump_ptr);
          printf("slot: %x\n", slot);
          printf("*slot: %x\n", *slot);
          printf("&header: %x\n", &header);
          printf("header: %x\n", header);
          printf("is_fwd: %x\n", header->is_forward_ptr);
          printf("is_arr: %d\n", header->is_array);
          printf("are_elements_ptrs: %ld\n", header->are_elements_ptrs);
          printf("length: %ld\n", header->length);
        }

        *slot = (header_t *)move(header);

        if (debug)
        {
          printf("\n--AFTER MOVE--\n");
          printf("*slot: %x\n", *slot);
          printf("other: %x\n", other);
          printf("other.is_fwd_ptr: %x\n", other->is_forward_ptr);
        }
      }
    }

    curr_frame_ptr = (uintptr_t *)curr_frame_ptr[-2];
  }

  // walk the stack.
  // for each frame:
  // 1. get pointer info
  // 2. walk through the stack frame
  // 3. walk to the parent frame

  // Using Cheney's algorithm.
  //
  // The range between scan_ptr and bump_ptr is the gray set.  We process these
  // elements from the scan_ptr side, and add new objects on the bump_ptr side,
  // effectively implementing breadth-first traversal.

  // // FIXME: When do I flip? Can I just flip at the end?
  header_t *scan_ptr = (header_t *)to_space;

  while ((uintptr_t *)scan_ptr < bump_ptr)
  {
    // Processing each struct just means having the pointers point to what the now-forwarded pointers point to? I think
    if (scan_ptr->is_array)
    {
      scan_array(scan_ptr);
    }
    else
    {
      scan_obj(scan_ptr);
    }

    scan_ptr += size_of(scan_ptr);
  }

  // Flip the heaps
  uintptr_t *tmp = to_space;
  to_space = from_space;
  from_space = tmp;

  // DO NOT REMOVE THESE LINES, THEY ARE USED BY THE AUTOGRADER
  gc_invocations++;
  gc_finish(bump_ptr - from_space);
}

// allocate memory; takes the number of words to allocate and returns a pointer
// to the allocated memory, which is guaranteed to be zero-initialized. Uses a
// bump allocator and calls the GC whenever needed; panics if out of memory.
void *_cflat_alloc(size_t num_words)
{
  assert(from_space && to_space);

  // FIXME: Undo after testing
  if ((bump_ptr - from_space) + num_words > heap_size / 2)
  {
    uintptr_t *curr_frame_ptr = ((uintptr_t **)__builtin_frame_address(0))[-2];
    gc(curr_frame_ptr);
  }

  if ((bump_ptr - from_space) + num_words > heap_size / 2)
  {
    _cflat_panic("error: out of memory.");
  }

  // Just a bump allocator
  void *p = bump_ptr;
  bump_ptr += num_words;
  memset(p, 0, num_words * WORDSIZE);
  return p;
}

// print the given 64-bit integer.
int64_t print_num(int64_t n)
{
  printf("%ld\n", n);
  return 0;
}

// print the given character.
int64_t print_char(int64_t c) { return putc(c, stdout); }

// read a 64-bit integer from standard in.
int64_t read_num()
{
  int64_t input;
  int result = scanf("%ld", &input);

  if (result == EOF || result == 0)
  {
    _cflat_panic("error: invalid input");
  }

  return input;
}
