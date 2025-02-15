# Register allocation notes (WIP)

- The register allocator is incompatible with the garbage collector, so
  backends using the register allocator must never call `_cflat_init_gc` and
  link to the runtime without the GC.