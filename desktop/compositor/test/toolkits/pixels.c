/* What first_frame.py asks of a picture (T620), in C since a picture has a
 * million pixels:  cc -O2 -shared -fPIC -o pixels.so pixels.c */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

/* PNG's own row filters undone, 4 bytes a pixel: `raw` (h rows of 1 + 4w bytes) into `out`. */
int unfilter(const uint8_t *raw, uint8_t *out, int w, int h)
{
    size_t n = (size_t)w * 4;
    for (int y = 0; y < h; y++) {
        int type = *raw++;
        uint8_t *row = out + n * y;
        const uint8_t *up = y ? row - n : NULL;
        if (type > 4)
            return -1;
        for (size_t x = 0; x < n; x++) {
            int a = x >= 4 ? row[x - 4] : 0, b = up ? up[x] : 0, c = up && x >= 4 ? up[x - 4] : 0, p = 0;
            if (type == 1)
                p = a;
            else if (type == 2)
                p = b;
            else if (type == 3)
                p = (a + b) / 2;
            else if (type == 4) {
                int da = abs(b - c), db = abs(a - c), dc = abs(a + b - 2 * c);
                p = da <= db && da <= dc ? a : db <= dc ? b : c;
            }
            row[x] = raw[x] + p;
        }
        raw += n;
    }
    return 0;
}

static int near_px(const uint8_t *a, const uint8_t *b, int by)
{
    return abs(a[0] - b[0]) <= by && abs(a[1] - b[1]) <= by && abs(a[2] - b[2]) <= by;
}

static int by_value(const void *a, const void *b)
{
    uint32_t x = *(const uint32_t *)a, y = *(const uint32_t *)b;
    return (x > y) - (x < y);
}

/* The share of a rectangle within 3 of its most common color, which goes to `color`. */
double flat(const uint8_t *px, int w, int x0, int y0, int x1, int y1, uint8_t *color)
{
    size_t n = (size_t)(x1 - x0) * (y1 - y0), i = 0, best = 0, same = 0;
    uint32_t *all = malloc(n * 4), mode = 0;
    if (!all || !n)
        return -1;
    for (int y = y0; y < y1; y++, i += x1 - x0)
        memcpy(all + i, px + ((size_t)y * w + x0) * 4, (size_t)(x1 - x0) * 4);
    qsort(all, n, 4, by_value);
    for (size_t from = 0, k = 1; k <= n; k++)
        if (k == n || all[k] != all[from]) {
            if (k - from > best)
                best = k - from, mode = all[from];
            from = k;
        }
    memcpy(color, &mode, 4);
    for (i = 0; i < n; i++)
        same += near_px((uint8_t *)(all + i), color, 3);
    free(all);
    return (double)same / n;
}

/* The share of a rectangle in which two pictures differ by more than 24 in a channel. */
double differ(const uint8_t *a, const uint8_t *b, int w, int x0, int y0, int x1, int y1)
{
    size_t d = 0;
    for (int y = y0; y < y1; y++)
        for (int x = x0; x < x1; x++)
            d += !near_px(a + ((size_t)y * w + x) * 4, b + ((size_t)y * w + x) * 4, 24);
    return (double)d / ((double)(x1 - x0) * (y1 - y0));
}
