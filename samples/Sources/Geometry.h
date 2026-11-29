#ifndef LX_GEOMETRY_H
#define LX_GEOMETRY_H

#include <stddef.h>

struct LXPoint {
    double x;
    double y;
};

struct LXPoint lx_point_add(struct LXPoint a, struct LXPoint b);
double lx_length(struct LXPoint point);
size_t lx_clamp_count(size_t value, size_t limit);

#endif /* LX_GEOMETRY_H */
