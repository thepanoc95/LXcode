#include "Geometry.h"

#include <math.h>
#include <stddef.h>

/*  C geometry helpers shared by the showcase. */

struct LXPoint lx_point_add(struct LXPoint a, struct LXPoint b) {
    struct LXPoint result = { .x = a.x + b.x, .y = a.y + b.y };
    return result;
}

double lx_length(struct LXPoint point) {
    return sqrt(point.x * point.x + point.y * point.y);
}

size_t lx_clamp_count(size_t value, size_t limit) {
    return value > limit ? limit : value;
}
