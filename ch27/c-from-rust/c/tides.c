#include "tides.h"

int tide_add(int a, int b) { return a + b; }

double tide_average(const Reading *readings, size_t len) {
    if (len == 0) {
        return 0.0;
    }
    double total = 0.0;
    for (size_t i = 0; i < len; i++) {
        total += readings[i].height;
    }
    return total / (double)len;
}

int tide_highest(const Reading *readings, size_t len, Reading *out) {
    if (len == 0) {
        return 0;
    }
    size_t best = 0;
    for (size_t i = 1; i < len; i++) {
        if (readings[i].height > readings[best].height) {
            best = i;
        }
    }
    *out = readings[best];
    return 1;
}

size_t tide_count_vowels(const char *text) {
    size_t count = 0;
    for (; *text != '\0'; text++) {
        switch (*text) {
        case 'a': case 'e': case 'i': case 'o': case 'u':
            count++;
        }
    }
    return count;
}

void tide_for_each(const Reading *readings, size_t len,
                   void (*visit)(const Reading *reading, void *data), void *data) {
    for (size_t i = 0; i < len; i++) {
        visit(&readings[i], data);
    }
}
