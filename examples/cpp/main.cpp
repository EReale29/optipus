// Optipus from C++: build a grid, query it with a camera, print what was culled.
// Build: see examples/cpp/README.md. SPDX-License-Identifier: MIT OR Apache-2.0
#include <cstdio>
#include <memory>
#include <vector>

#include "optipus.h"

int main() {
    // RAII wrapper so the grid is freed on every path.
    std::unique_ptr<OptipusGrid, decltype(&optipus_grid_free)> grid(optipus_grid_new(0.25f),
                                                                    &optipus_grid_free);
    if (!grid) return 1;

    // 100 x 100 small boxes on the XY plane at depth z = 0.5 (inside clip space).
    uint32_t id = 0;
    for (int x = 0; x < 100; ++x) {
        for (int y = 0; y < 100; ++y, ++id) {
            const float fx = -2.0f + x * 0.04f, fy = -2.0f + y * 0.04f;
            const float mn[3] = {fx, fy, 0.45f}, mx[3] = {fx + 0.01f, fy + 0.01f, 0.55f};
            optipus_grid_insert(grid.get(), id, mn, mx);
        }
    }

    // Identity view-projection: the visible volume is x, y in [-1, 1], z in [0, 1].
    const float identity[16] = {1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1};
    std::vector<uint32_t> visible(id);
    OptipusCullStats stats{};
    const size_t n = optipus_grid_query(grid.get(), identity, true, visible.data(), visible.size(), &stats);

    std::printf("optipus %s\n", optipus_version());
    std::printf("objects: %u, visible: %zu, tested one by one: %u\n", id, n, stats.objects_tested);
    return n == stats.visible ? 0 : 2;
}
