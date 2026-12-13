/* Optipus C API. SPDX-License-Identifier: MIT OR Apache-2.0
 * Link against the optipus_ffi static or shared library built by `cargo build -p optipus-ffi`.
 * Matrices are column-major, 16 floats. Handles must not be used after optipus_grid_free.
 * A grid handle is not thread-safe: use it from one thread at a time. */
#ifndef OPTIPUS_H
#define OPTIPUS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct OptipusGrid OptipusGrid;

typedef struct OptipusCullStats {
    uint32_t cells_tested;
    uint32_t cells_rejected;
    uint32_t cells_accepted;
    uint32_t objects_tested;
    uint32_t visible; /* may exceed the number written when the buffer is too small */
} OptipusCullStats;

/* Returns NULL if cell_size is not a positive finite number. */
OptipusGrid *optipus_grid_new(float cell_size);
void optipus_grid_free(OptipusGrid *grid);
/* min and max point to 3 floats each. Inserting an existing id moves the object. */
bool optipus_grid_insert(OptipusGrid *grid, uint32_t id, const float *min, const float *max);
bool optipus_grid_remove(OptipusGrid *grid, uint32_t id);
/* Writes up to capacity ids to out and returns the count written. stats may be NULL. */
size_t optipus_grid_query(OptipusGrid *grid, const float *view_proj, bool depth_zero_to_one,
                          uint32_t *out, size_t capacity, OptipusCullStats *stats);
const char *optipus_version(void);

#ifdef __cplusplus
}
#endif

#endif /* OPTIPUS_H */
