/* Exercise 3's C function. */
#include <stddef.h>

/* Writes the smallest and largest of `len` values to `*min` and `*max` and returns 1,
   or returns 0 and writes nothing if `len` is 0. */
int stats_min_max(const int *values, size_t len, int *min, int *max) {
    if (len == 0) {
        return 0;
    }
    *min = values[0];
    *max = values[0];
    for (size_t i = 1; i < len; i++) {
        if (values[i] < *min) {
            *min = values[i];
        }
        if (values[i] > *max) {
            *max = values[i];
        }
    }
    return 1;
}
