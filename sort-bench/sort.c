/*
 * Reads int32 numbers from a binary file, sorts a fresh copy with bubble sort
 * and another fresh copy with merge sort, and prints how long each took.
 *
 * Build: gcc -O2 -Wall -Wextra -o sort sort.c
 * Usage: ./sort numbers.bin
 */

#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static double now_seconds(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec + (double)ts.tv_nsec / 1e9;
}

static int is_sorted(const int32_t *a, size_t n) {
    for (size_t i = 1; i < n; i++) {
        if (a[i - 1] > a[i]) return 0;
    }
    return 1;
}

/* O(n^2), with an early-exit flag for already-sorted input. */
static void bubble_sort(int32_t *a, size_t n) {
    for (size_t end = n; end > 1; end--) {
        int swapped = 0;
        for (size_t j = 0; j + 1 < end; j++) {
            if (a[j] > a[j + 1]) {
                int32_t tmp = a[j];
                a[j] = a[j + 1];
                a[j + 1] = tmp;
                swapped = 1;
            }
        }
        if (!swapped) break;
    }
}

/* Top-down merge sort, O(n log n). */
static void merge_sort_rec(int32_t *a, int32_t *tmp, size_t lo, size_t hi) {
    if (hi - lo < 2) return;

    size_t mid = lo + (hi - lo) / 2;
    merge_sort_rec(a, tmp, lo, mid);
    merge_sort_rec(a, tmp, mid, hi);

    size_t i = lo, j = mid, k = lo;
    while (i < mid && j < hi) {
        tmp[k++] = (a[i] <= a[j]) ? a[i++] : a[j++];
    }
    while (i < mid) tmp[k++] = a[i++];
    while (j < hi) tmp[k++] = a[j++];

    memcpy(a + lo, tmp + lo, (hi - lo) * sizeof *a);
}

static void merge_sort(int32_t *a, size_t n) {
    int32_t *tmp = malloc(n * sizeof *tmp);
    if (!tmp) {
        fprintf(stderr, "out of memory\n");
        exit(EXIT_FAILURE);
    }
    merge_sort_rec(a, tmp, 0, n);
    free(tmp);
}

static int32_t *read_file(const char *path, size_t *count_out) {
    FILE *f = fopen(path, "rb");
    if (!f) {
        fprintf(stderr, "cannot open %s: %s\n", path, strerror(errno));
        exit(EXIT_FAILURE);
    }

    if (fseek(f, 0, SEEK_END) != 0) {
        fprintf(stderr, "cannot seek %s: %s\n", path, strerror(errno));
        exit(EXIT_FAILURE);
    }
    long bytes = ftell(f);
    if (bytes < 0 || bytes % 4 != 0) {
        fprintf(stderr, "%s is not a file of int32 values (size %ld)\n", path, bytes);
        exit(EXIT_FAILURE);
    }
    rewind(f);

    size_t count = (size_t)bytes / 4;
    int32_t *data = malloc(count * sizeof *data);
    if (!data) {
        fprintf(stderr, "out of memory\n");
        exit(EXIT_FAILURE);
    }
    if (fread(data, sizeof *data, count, f) != count) {
        fprintf(stderr, "short read from %s\n", path);
        exit(EXIT_FAILURE);
    }
    fclose(f);

    *count_out = count;
    return data;
}

int main(int argc, char **argv) {
    const char *path = (argc > 1) ? argv[1] : "numbers.bin";

    size_t n = 0;
    int32_t *original = read_file(path, &n);
    printf("Loaded %zu numbers from %s\n", n, path);

    int32_t *bubble = malloc(n * sizeof *bubble);
    int32_t *merge = malloc(n * sizeof *merge);
    if (!bubble || !merge) {
        fprintf(stderr, "out of memory\n");
        return EXIT_FAILURE;
    }
    memcpy(bubble, original, n * sizeof *original);
    memcpy(merge, original, n * sizeof *original);

    double t0 = now_seconds();
    bubble_sort(bubble, n);
    double t_bubble = now_seconds() - t0;

    t0 = now_seconds();
    merge_sort(merge, n);
    double t_merge = now_seconds() - t0;

    int ok_bubble = is_sorted(bubble, n);
    int ok_merge = is_sorted(merge, n);
    int same = (n == 0 || memcmp(bubble, merge, n * sizeof *bubble) == 0);

    printf("\nResults for %zu numbers\n", n);
    printf("  Bubble sort: %10.3f s (%.3f ms)  [%s]\n", t_bubble, t_bubble * 1e3,
           ok_bubble ? "sorted OK" : "NOT SORTED");
    printf("  Merge sort:  %10.3f s (%.3f ms)  [%s]\n", t_merge, t_merge * 1e3,
           ok_merge ? "sorted OK" : "NOT SORTED");
    printf("  Outputs match: %s\n", same ? "yes" : "NO");
    if (t_merge > 0.0 && t_bubble > 0.0) {
        printf("  Merge sort is %.0fx faster\n", t_bubble / t_merge);
    }

    free(original);
    free(bubble);
    free(merge);
    return (ok_bubble && ok_merge && same) ? 0 : 1;
}
