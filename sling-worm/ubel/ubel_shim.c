// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "ubel/ubel_shim.c"
// ============================================================================
#include <stdint.h>
#include <stdlib.h>

void ubel_panic(const uint8_t *msg, int64_t len) {
    (void)msg;
    (void)len;
    abort();
}

void ubel_trap_div_zero(void) {
    abort();
}

void ubel_trap_no_return(void) {
    abort();
}
