/* A small C library: tide readings and some text. */
#ifndef TIDES_H
#define TIDES_H

#include <stddef.h>

typedef struct {
    double height; /* metres */
    int hour;      /* 0 to 23 */
} Reading;

/* The sum of two numbers. */
int tide_add(int a, int b);

/* The average height of `len` readings, or 0 if there are none. */
double tide_average(const Reading *readings, size_t len);

/* Copies the highest reading to `*out` and returns 1, or returns 0 if `len` is 0. */
int tide_highest(const Reading *readings, size_t len, Reading *out);

/* How many of the letters a, e, i, o and u a NUL-terminated string holds. */
size_t tide_count_vowels(const char *text);

/* Calls `visit` with each reading, passing `data` along unchanged. */
void tide_for_each(const Reading *readings, size_t len,
                   void (*visit)(const Reading *reading, void *data), void *data);

#endif
