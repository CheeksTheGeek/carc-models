// Stubs for the VProc/PLI symbols the leaf C modules reference, and exported wrappers of header-only (static inline)
// functions that differential tests need. Agents append wrappers here under a comment naming their module.
#include <stdint.h>
#include <stdlib.h>
#include <stdio.h>
int VWrite(unsigned addr, unsigned data, int delta, unsigned node) { (void)delta; (void)node; fprintf(stderr, "cref: VWrite(%x, %x)\n", addr, data); if (addr) abort(); return 0; }
int getArgs(void *a, void *b) { (void)a; (void)b; return 0; }
int updateArgs(void *a, void *b) { (void)a; (void)b; return 0; }
void *vpi_handle(int t, void *r) { (void)t; (void)r; return 0; }
