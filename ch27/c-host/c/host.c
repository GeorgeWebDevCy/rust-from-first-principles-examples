/* A C program's part: it uses the Rust tally through its header, as any C code would. */
#include <stdio.h>
#include "tally.h"

int run_host(void) {
    Tally *tally = tally_new();
    int added = tally_add(tally, "Fog over the harbour. The fog lifts; the ships go out.");
    printf("C: added %d words\n", added);
    printf("C: \"fog\" counted %u times\n", tally_count(tally, "fog"));
    printf("C: \"gulls\" counted %u times\n", tally_count(tally, "gulls"));

    char *word = tally_most_common(tally);
    if (word != NULL) {
        printf("C: most common word: %s\n", word);
        tally_string_free(word); /* Rust allocated it, so Rust frees it. */
    }
    tally_free(tally);
    fflush(stdout);
    return added;
}
