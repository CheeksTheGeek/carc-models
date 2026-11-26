// Stubs for the VProc/PLI symbols the leaf C modules reference, and exported wrappers of header-only (static inline)
// functions that differential tests need. Agents append wrappers here under a comment naming their module.
#include <stdint.h>
#include <stdlib.h>
#include <stdio.h>
int VWrite(unsigned addr, unsigned data, int delta, unsigned node) { (void)delta; (void)node; fprintf(stderr, "cref: VWrite(%x, %x)\n", addr, data); if (addr) abort(); return 0; }
int getArgs(void *a, void *b) { (void)a; (void)b; return 0; }
int updateArgs(void *a, void *b) { (void)a; (void)b; return 0; }
void *vpi_handle(int t, void *r) { (void)t; (void)r; return 0; }

// A2: exported wrappers of the header-only (static inline) flit_dlp.h and tlp_prefix.h functions
#include "flit_dlp.h"
#include "tlp_prefix.h"
void a2_FlitDlpEncode(const FlitDlp_t *d, uint8_t dlp[6]) { FlitDlpEncode(d, dlp); }
void a2_FlitDlpDecode(const uint8_t dlp[6], FlitDlp_t *d) { FlitDlpDecode(dlp, d); }
void a2_FlitDlpIdle(uint8_t dlp[6]) { FlitDlpIdle(dlp); }
void a2_FlitDlpNop(unsigned next_tx_seq, uint8_t dlp[6]) { FlitDlpNop(next_tx_seq, dlp); }
void a2_FlitDlpPayload(unsigned seq, uint8_t dlp[6]) { FlitDlpPayload(seq, dlp); }
void a2_FlitDlpAckNak(int replay_cmd, unsigned last_seq, uint8_t dlp[6]) { FlitDlpAckNak(replay_cmd, last_seq, dlp); }
unsigned a2_FlitOptFcEncode(const FlitOptFc_t *f) { return FlitOptFcEncode(f); }
int a2_FlitOptFcDecode(unsigned payload, FlitOptFc_t *out) { return FlitOptFcDecode(payload, out); }
unsigned a2_FlitMarkerEncode(const FlitMarker_t *m) { return FlitMarkerEncode(m); }
int a2_FlitMarkerDecode(unsigned payload, FlitMarker_t *out) { return FlitMarkerDecode(payload, out); }
int a2_TlpPrefixSkip(uint16_t *hdr, int maxelems, int *npfx) { return TlpPrefixSkip(hdr, maxelems, npfx); }
