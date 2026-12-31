/*
 * The screen of a computer that cannot start (D425, os/docs/cannot-start.md).
 *
 * A UEFI application: it runs from the boot menu, before any system, and needs
 * only the firmware. No library and no EFI headers: what it uses of the UEFI
 * specification is declared here. It is built for a windows-msvc target, so
 * the calling convention is the firmware's without a word in the source.
 *
 * Told by the entry that starts it (the options line, its load options):
 *   installation    show the words for an installation cut before its end
 *   wait=SECONDS    turn off sooner than after 5 minutes (tests; a longer
 *                   wait is not taken)
 *
 * Reads the variable RougeStartFailed, written by whatever saw the last start
 * fail: one letter (where), then optionally a space and the version. Without
 * it the letter is A (every version is out of tries), or E on the screen of an
 * installation, and the version is the newest entry's.
 *
 * With the firmware's graphics the screen is drawn here, with letters of the
 * desktop's font rasterised at build time; without them it is the firmware's
 * plain text, which is also what a serial console shows.
 *
 * Writes RougeStartScreen: the screen, the code and what was chosen. A choice
 * of a version is the loader's one-shot variable, so nothing on a disk is
 * written.
 */

typedef unsigned char u8;
typedef unsigned short u16, c16;
typedef unsigned int u32;
typedef unsigned long long u64, uintn, status;
typedef void *handle, *event;

#define ERROR(s) ((s) >> 63)

struct guid { u32 a; u16 b, c; u8 d[8]; };
struct header { u64 signature; u32 revision, size, crc32, reserved; };

struct output_mode { int max_mode, mode, attribute, column, row; u8 cursor; };
struct output {
    void *reset;
    status (*string)(struct output *, const c16 *);
    void *test_string;
    status (*query_mode)(struct output *, uintn, uintn *, uintn *);
    void *set_mode;
    status (*set_attribute)(struct output *, uintn);
    status (*clear)(struct output *);
    status (*set_position)(struct output *, uintn, uintn);
    status (*enable_cursor)(struct output *, u8);
    struct output_mode *mode;
};

struct key { u16 scan; c16 ch; };
struct input {
    status (*reset)(struct input *, u8);
    status (*read)(struct input *, struct key *);
    event wait_for_key;
};

struct boot_services {
    struct header hdr;
    void *raise_tpl, *restore_tpl, *allocate_pages, *free_pages, *get_memory_map;
    status (*allocate_pool)(int, uintn, void **);
    void *free_pool;
    status (*create_event)(u32, uintn, void *, void *, event *);
    status (*set_timer)(event, int, u64);
    status (*wait_for_event)(uintn, event *, uintn *);
    void *signal_event, *close_event, *check_event;
    void *install_protocol, *reinstall_protocol, *uninstall_protocol;
    status (*handle_protocol)(handle, const struct guid *, void **);
    void *reserved, *register_protocol_notify, *locate_handle, *locate_device_path;
    void *install_configuration_table, *load_image, *start_image, *exit;
    void *unload_image, *exit_boot_services, *get_next_monotonic_count, *stall;
    status (*set_watchdog)(uintn, u64, uintn, const c16 *);
    void *connect_controller, *disconnect_controller, *open_protocol, *close_protocol;
    void *open_protocol_information, *protocols_per_handle, *locate_handle_buffer;
    status (*locate_protocol)(const struct guid *, void *, void **);
};

struct runtime_services {
    struct header hdr;
    void *get_time, *set_time, *get_wakeup_time, *set_wakeup_time;
    void *set_virtual_address_map, *convert_pointer;
    status (*get_variable)(const c16 *, const struct guid *, u32 *, uintn *, void *);
    void *get_next_variable_name;
    status (*set_variable)(const c16 *, const struct guid *, u32, uintn, const void *);
    void *get_next_high_monotonic_count;
    void (*reset_system)(int, status, uintn, const void *);
};

struct system_table {
    struct header hdr;
    c16 *vendor;
    u32 revision;
    handle console_in_handle;
    struct input *in;
    handle console_out_handle;
    struct output *out;
    handle error_handle;
    struct output *error;
    struct runtime_services *rt;
    struct boot_services *bs;
};

struct loaded_image {
    u32 revision;
    handle parent;
    struct system_table *system;
    handle device;
    void *path, *reserved;
    u32 options_size;
    void *options;
};

struct file {
    u64 revision;
    status (*open)(struct file *, struct file **, const c16 *, u64, u64);
    status (*close)(struct file *);
    void *delete;
    status (*read)(struct file *, uintn *, void *);
};
struct file_system {
    u64 revision;
    status (*open_volume)(struct file_system *, struct file **);
};
struct file_info {
    u64 size, file_size, physical_size;
    u8 times[48];
    u64 attribute;
    c16 name[];
};

struct pixel { u8 blue, green, red, reserved; };
struct graphics_info { u32 version, width, height; };
struct graphics_mode { u32 max_mode, mode; struct graphics_info *info; };
struct graphics {
    void *query_mode, *set_mode;
    status (*blt)(struct graphics *, struct pixel *, int, uintn, uintn, uintn, uintn,
                  uintn, uintn, uintn);
    struct graphics_mode *mode;
};

static const struct guid loaded_image_protocol =
    { 0x5b1b31a1, 0x9562, 0x11d2, { 0x8e, 0x3f, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b } };
static const struct guid file_system_protocol =
    { 0x964e5b22, 0x6459, 0x11d2, { 0x8e, 0x39, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b } };
static const struct guid graphics_protocol =
    { 0x9042a9de, 0x23dc, 0x4a38, { 0x96, 0xfb, 0x7a, 0xde, 0xd0, 0x80, 0x51, 0x6a } };
/* systemd-boot's variables (the Boot Loader Interface). */
static const struct guid loader_guid =
    { 0x4a67b082, 0x0a4c, 0x41cf, { 0xb6, 0xc7, 0x44, 0x0b, 0x29, 0xbb, 0x8c, 0x4f } };
/* Ours. */
static const struct guid rouge_guid =
    { 0x4466e527, 0xf888, 0x45c4, { 0xbe, 0x44, 0x91, 0x8f, 0x1f, 0xb0, 0x7f, 0xb6 } };

#define VARIABLE_KEPT 7u /* non-volatile, boot and run time */
#define WAIT_SECONDS 300

struct row { const char *text; int choice; };
enum { TRY_AGAIN = 1, TRY_EARLIER = 2, TURN_OFF = 3, RESTART = 4 };
#include "words.h"

/* The compiler may call these for copies and clears of its own. */
void *memset(void *d, int c, u64 n)
{
    volatile u8 *p = d;
    while (n--)
        *p++ = (u8)c;
    return d;
}

void *memcpy(void *d, const void *s, u64 n)
{
    volatile u8 *p = d;
    const u8 *q = s;
    while (n--)
        *p++ = *q++;
    return d;
}

static struct system_table *st;

/* ---- Strings -------------------------------------------------------------- */

static int length(const char *s)
{
    int n = 0;
    while (s[n])
        n++;
    return n;
}

static void append(char *to, int size, const char *s)
{
    int n = length(to);
    while (*s && n < size - 1)
        to[n++] = *s++;
    to[n] = 0;
}

/* {code} and {address} filled in. */
static void fill(char *to, int size, const char *from, const char *code)
{
    to[0] = 0;
    while (*from) {
        const char *with = 0;
        int skip = 0;
        if (from[0] == '{' && from[1] == 'c') {
            with = code;
            skip = 6;
        } else if (from[0] == '{' && from[1] == 'a') {
            with = ADDRESS;
            skip = 9;
        }
        if (with) {
            append(to, size, with);
            from += skip;
        } else {
            char one[2] = { *from++, 0 };
            append(to, size, one);
        }
    }
}

static void print(const char *s)
{
    c16 wide[128];
    int n = 0;
    while (s[n] && n < 127) {
        wide[n] = (u8)s[n];
        n++;
    }
    wide[n] = 0;
    st->out->string(st->out, wide);
}

/* ---- The QR code: version 5, level M, bytes, mask 0 ----------------------- */

#define QR 37           /* modules a side */
#define QR_DATA 86      /* data codewords, in two blocks */
#define QR_BLOCK 43
#define QR_CHECK 24     /* error correction codewords a block */

static u8 qr_dark[QR][QR], qr_fixed[QR][QR];

static u8 gf_multiply(u8 a, u8 b)
{
    int r = 0;
    for (int i = 7; i >= 0; i--) {
        r = (r << 1) ^ ((r >> 7) * 0x11d);
        r ^= ((b >> i) & 1) * a;
    }
    return (u8)r;
}

static void qr_checks(const u8 *data, u8 *check)
{
    u8 poly[QR_CHECK] = { 0 }, root = 1;
    /* The generator polynomial, without its leading 1. */
    poly[QR_CHECK - 1] = 1;
    for (int i = 0; i < QR_CHECK; i++) {
        for (int j = 0; j < QR_CHECK; j++) {
            poly[j] = gf_multiply(poly[j], root);
            if (j + 1 < QR_CHECK)
                poly[j] ^= poly[j + 1];
        }
        root = gf_multiply(root, 2);
    }
    for (int j = 0; j < QR_CHECK; j++)
        check[j] = 0;
    for (int i = 0; i < QR_BLOCK; i++) {
        u8 factor = data[i] ^ check[0];
        for (int j = 0; j < QR_CHECK; j++)
            check[j] = (j + 1 < QR_CHECK ? check[j + 1] : 0) ^ gf_multiply(poly[j], factor);
    }
}

static void qr_set(int x, int y, int dark)
{
    if (x >= 0 && x < QR && y >= 0 && y < QR) {
        qr_dark[y][x] = (u8)dark;
        qr_fixed[y][x] = 1;
    }
}

/* A square of rings around (x, y): dark where the ring's number says. */
static void qr_square(int x, int y, int size, int light1, int light2)
{
    for (int dy = -size; dy <= size; dy++)
        for (int dx = -size; dx <= size; dx++) {
            int ax = dx < 0 ? -dx : dx, ay = dy < 0 ? -dy : dy;
            int ring = ax > ay ? ax : ay;
            qr_set(x + dx, y + dy, ring != light1 && ring != light2);
        }
}

/* Returns 0 when the text does not fit. */
static int qr_make(const char *text)
{
    static u8 data[QR_DATA], all[2 * (QR_BLOCK + QR_CHECK)];
    int n = length(text), i = 0;
    if (n > QR_DATA - 2)
        return 0;
    /* Mode 0100 (bytes), 8 bits of length, the bytes, 0000, padding. */
    data[i++] = (u8)(0x40 | (n >> 4));
    data[i++] = (u8)((n << 4) | ((n ? (u8)text[0] : 0) >> 4));
    for (int k = 0; k < n; k++)
        data[i++] = (u8)(((u8)text[k] << 4) | (k + 1 < n ? (u8)text[k + 1] >> 4 : 0));
    for (int pad = 0; i < QR_DATA; pad ^= 1)
        data[i++] = pad ? 0x11 : 0xec;
    for (int b = 0; b < 2; b++) {
        u8 check[QR_CHECK];
        qr_checks(data + b * QR_BLOCK, check);
        for (int k = 0; k < QR_BLOCK; k++)
            all[2 * k + b] = data[b * QR_BLOCK + k];
        for (int k = 0; k < QR_CHECK; k++)
            all[2 * QR_BLOCK + 2 * k + b] = check[k];
    }

    memset(qr_dark, 0, sizeof(qr_dark));
    memset(qr_fixed, 0, sizeof(qr_fixed));
    for (int k = 0; k < QR; k++) {          /* timing */
        qr_set(6, k, !(k & 1));
        qr_set(k, 6, !(k & 1));
    }
    qr_square(3, 3, 4, 2, 4);               /* three finders and their margins */
    qr_square(QR - 4, 3, 4, 2, 4);
    qr_square(3, QR - 4, 4, 2, 4);
    qr_square(30, 30, 2, 1, -1);            /* alignment */
    /* Format bits of level M with mask 0: 101010000010010. */
    for (int k = 0; k < 15; k++) {
        int bit = (0x5412 >> k) & 1;
        if (k < 6)
            qr_set(8, k, bit);
        else if (k < 8)
            qr_set(8, k + 1, bit);
        else if (k == 8)
            qr_set(7, 8, bit);
        else
            qr_set(14 - k, 8, bit);
        if (k < 8)
            qr_set(QR - 1 - k, 8, bit);
        else
            qr_set(8, QR - 15 + k, bit);
    }
    qr_set(8, QR - 8, 1);

    /* The codewords, up and down in columns of two, from the right. */
    int bit = 0, bits = (int)sizeof(all) * 8;
    for (int right = QR - 1; right >= 1; right -= 2) {
        if (right == 6)
            right = 5;
        for (int v = 0; v < QR; v++)
            for (int side = 0; side < 2; side++) {
                int x = right - side;
                int y = ((right + 1) & 2) ? v : QR - 1 - v;
                if (qr_fixed[y][x])
                    continue;
                int dark = 0;
                if (bit < bits)
                    dark = (all[bit >> 3] >> (7 - (bit & 7))) & 1;
                bit++;
                qr_dark[y][x] = (u8)(dark ^ !((x + y) & 1));
            }
    }
    return 1;
}

/* ---- Drawing -------------------------------------------------------------- */

struct glyph { u32 offset; u16 advance; short left, top; u16 width, height; u8 code; };
struct face { int ascent, line, count; const struct glyph *glyphs; };
#include "fonts.h"

static const struct pixel BLACK = { 0, 0, 0, 0 }, WHITE = { 255, 255, 255, 0 };
static const struct pixel TEXT = { 236, 234, 234, 0 }, BAR = { 236, 234, 234, 0 };
static const struct pixel ON_BAR = { 16, 14, 14, 0 };

static struct graphics *screen;     /* 0: the firmware's text */
static struct pixel *canvas;        /* one line is composed here */
static const struct face *body, *heading;

static const struct glyph *glyph_of(const struct face *f, char c)
{
    for (int i = 0; i < f->count; i++)
        if (f->glyphs[i].code == (u8)c)
            return &f->glyphs[i];
    return &f->glyphs[0];               /* a space */
}

static int text_width(const struct face *f, const char *s)
{
    int w = 0;
    while (*s)
        w += glyph_of(f, *s++)->advance;
    return (w + 63) / 64;
}

static status fill_rect(struct pixel colour, int x, int y, int w, int h)
{
    return screen->blt(screen, &colour, 0, 0, 0, (uintn)x, (uintn)y, (uintn)w, (uintn)h, 0);
}

static u8 mix(u8 under, u8 over, int step)
{
    return (u8)(under + (over - under) * step / 15);
}

static void blend(struct pixel *p, struct pixel over, int step)
{
    p->blue = mix(p->blue, over.blue, step);
    p->green = mix(p->green, over.green, step);
    p->red = mix(p->red, over.red, step);
}

/* How much of pixel (i, j) is inside a w by h box whose corners have radius
 * r, 0 to 15: sixteen points of the pixel are tried, in eighths of one. */
static int inside(int i, int j, int w, int h, int r)
{
    if (i >= w - r)
        i = w - 1 - i;
    if (j >= h - r)
        j = h - 1 - j;
    if (i >= r || j >= r)
        return 15;
    int in = 0;
    for (int b = 1; b < 8; b += 2)
        for (int a = 1; a < 8; a += 2) {
            int dx = 8 * (r - i) - a, dy = 8 * (r - j) - b;
            in += dx * dx + dy * dy <= 64 * r * r;
        }
    return in * 15 / 16;
}

/*
 * One line of text in a box of `width` pixels at (x, y), `inset` from its
 * left. A bar has rounded corners, of radius `round`, on black.
 */
static void draw_line(const struct face *f, const char *s, int x, int y, int width,
                      int inset, struct pixel ink, struct pixel back, int round)
{
    int height = f->line;
    for (int j = 0; j < height; j++)
        for (int i = 0; i < width; i++) {
            canvas[j * width + i] = BLACK;
            blend(&canvas[j * width + i], back, inside(i, j, width, height, round));
        }
    int at = inset * 64;
    for (; *s; s++) {
        const struct glyph *g = glyph_of(f, *s);
        const u8 *data = glyph_data + g->offset;
        int left = (at + 32) / 64 + g->left, top = f->ascent - g->top;
        int step = 0, run = 0;
        for (int j = 0; j < g->height; j++)
            for (int i = 0; i < g->width; i++) {
                if (!run) {
                    step = *data >> 4;
                    run = (*data++ & 15) + 1;
                }
                run--;
                int cx = left + i, cy = top + j;
                if (!step || cx < 0 || cx >= width || cy < 0 || cy >= height)
                    continue;
                blend(&canvas[cy * width + cx], ink, step);
            }
        at += g->advance;
    }
    screen->blt(screen, canvas, 2, 0, 0, (uintn)x, (uintn)y, (uintn)width, (uintn)height, 0);
}

/* The code on a white panel with round corners, `module` pixels a module.
 * The radius is half the margin around the code. */
static void qr_draw(int x, int y, int module)
{
    int side = (QR + 8) * module, r = 2 * module;
    fill_rect(WHITE, x, y, side, side);
    for (int corner = 0; corner < 4; corner++) {
        int left = corner & 1 ? side - r : 0, top = corner & 2 ? side - r : 0;
        for (int j = 0; j < r; j++)
            for (int i = 0; i < r; i++) {
                canvas[j * r + i] = BLACK;
                blend(&canvas[j * r + i], WHITE, inside(left + i, top + j, side, side, r));
            }
        screen->blt(screen, canvas, 2, 0, 0, (uintn)(x + left), (uintn)(y + top),
                    (uintn)r, (uintn)r, 0);
    }
    for (int j = 0; j < QR; j++)
        for (int i = 0; i < QR; i++)
            if (qr_dark[j][i])
                fill_rect(BLACK, x + (i + 4) * module, y + (j + 4) * module, module, module);
}

/* ---- What is on the disk -------------------------------------------------- */

struct entry { char id[128], sort_key[64], version[32]; };

/* The two versions the loader would take first: [0] newest, [1] earlier. */
static struct entry entries[2];
static int entry_count;

static int compare(const char *a, const char *b)
{
    while (*a && *a == *b)
        a++, b++;
    return (u8)*a - (u8)*b;
}

/* The value of "key value" in an entry file's text, or empty. */
static void value(const char *text, const char *key, char *to, int size)
{
    to[0] = 0;
    while (*text) {
        int k = 0;
        while (key[k] && text[k] == key[k])
            k++;
        if (!key[k] && (text[k] == ' ' || text[k] == '\t')) {
            text += k;
            while (*text == ' ' || *text == '\t')
                text++;
            int n = 0;
            while (*text && *text != '\n' && *text != '\r' && n < size - 1)
                to[n++] = *text++;
            to[n] = 0;
            return;
        }
        while (*text && *text++ != '\n')
            ;
    }
}

/* name+LEFT[-DONE].conf is the entry name.conf. Returns 0 for other files. */
static int entry_id(const c16 *name, char *id, int size)
{
    int n = 0;
    while (name[n]) {
        if (n >= size - 1 || name[n] < 32 || name[n] > 126)
            return 0;
        id[n] = (char)name[n];
        n++;
    }
    id[n] = 0;
    if (n < 6 || id[0] == '.' || compare(id + n - 5, ".conf"))
        return 0;
    for (int i = n - 6; i > 0; i--) {
        if (id[i] == '+') {
            id[i] = 0;
            append(id, size, ".conf");
            break;
        }
        if (!((id[i] >= '0' && id[i] <= '9') || id[i] == '-'))
            break;
    }
    return 1;
}

/* Newer comes first: the lower sort-key, then the higher version. */
static int before(const struct entry *a, const struct entry *b)
{
    int key = compare(a->sort_key, b->sort_key);
    return key ? key < 0 : compare(a->version, b->version) > 0;
}

static void add(const struct entry *e)
{
    if (entry_count < 2)
        entry_count++;
    else if (!before(e, &entries[1]))
        return;
    entries[entry_count - 1] = *e;
    if (entry_count == 2 && before(&entries[1], &entries[0])) {
        static struct entry swap;
        swap = entries[0];
        entries[0] = entries[1];
        entries[1] = swap;
    }
}

static void read_entries(handle device)
{
    static union { struct file_info info; u8 bytes[1024]; } found;
    static char text[4096];
    static struct entry e;
    struct file_system *fs = 0;
    struct file *root = 0, *dir = 0, *file = 0;
    if (ERROR(st->bs->handle_protocol(device, &file_system_protocol, (void **)&fs))
        || ERROR(fs->open_volume(fs, &root))
        || ERROR(root->open(root, &dir, u"\\loader\\entries", 1, 0)))
        return;
    for (int i = 0; i < 64; i++) {
        uintn size = sizeof(found) - 2;
        if (ERROR(dir->read(dir, &size, &found)) || !size)
            break;
        memset(&e, 0, sizeof(e));
        if (!entry_id(found.info.name, e.id, sizeof(e.id))
            || ERROR(dir->open(dir, &file, found.info.name, 1, 0)))
            continue;
        uintn n = sizeof(text) - 1;
        if (!ERROR(file->read(file, &n, text))) {
            text[n] = 0;
            value(text, "sort-key", e.sort_key, sizeof(e.sort_key));
            value(text, "version", e.version, sizeof(e.version));
            /* bootc's own entries only: not ours, not the firmware's. */
            if (e.sort_key[0] == 'b' && e.sort_key[1] == 'o' && e.sort_key[2] == 'o'
                && e.sort_key[3] == 't' && e.sort_key[4] == 'c')
                add(&e);
        }
        file->close(file);
    }
    dir->close(dir);
    root->close(root);
}

/* ---- The screen ----------------------------------------------------------- */

/* What systemd-boot reads to list this program by itself from EFI/Linux: its
 * sort key puts it after bootc's entries ("bootc-..."), and before them only
 * once they are all out of tries. */
__attribute__((section(".osrel"), used)) static const char osrel[] =
    "PRETTY_NAME=\"Help with starting\"\n"
    "IMAGE_ID=rouge-cannot-start\n"
    "ID=rouge-cannot-start\n";

/* There is no kernel here. systemd's readers of EFI/Linux (bootctl, the login
 * service) take a program for a readable one only with this section beside
 * .osrel; without it they try the file 256 times and log each (T2113).
 * systemd-boot does not look at it. */
__attribute__((section(".linux"), used)) static const char no_kernel[] = "no kernel";

static int word_in(const c16 *options, u32 bytes, const char *word, int *number)
{
    u32 n = bytes / 2;
    for (u32 i = 0; options && i < n; i++) {
        if (i && options[i - 1] != ' ')
            continue;
        u32 k = 0;
        while (word[k] && i + k < n && options[i + k] == (u8)word[k])
            k++;
        if (word[k])
            continue;
        if (!number)
            return i + k == n || !options[i + k] || options[i + k] == ' ';
        int v = 0;
        for (k += i; k < n && options[k] >= '0' && options[k] <= '9' && v < 100000; k++)
            v = v * 10 + (options[k] - '0');
        *number = v;
        return 1;
    }
    return 0;
}

/* The words of \EFI\rouge\cannot-start.words, read as the load options are:
 * the loader passes none to a program it lists by itself. The installer
 * writes "installation" there. */
static u32 read_words(handle device, c16 *words, u32 size)
{
    static char text[64];
    struct file_system *fs = 0;
    struct file *root = 0, *file = 0;
    uintn n = sizeof(text);
    if (ERROR(st->bs->handle_protocol(device, &file_system_protocol, (void **)&fs))
        || ERROR(fs->open_volume(fs, &root)))
        return 0;
    if (ERROR(root->open(root, &file, u"\\EFI\\rouge\\cannot-start.words", 1, 0)))
        n = 0;
    else {
        if (ERROR(file->read(file, &n, text)))
            n = 0;
        file->close(file);
    }
    root->close(root);
    u32 i = 0;
    for (; i < n && i < size; i++)
        words[i] = text[i] == '\n' || text[i] == '\r' ? ' ' : (c16)(u8)text[i];
    return i * 2;
}

/* "B-1.20261224.2900" */
static void make_code(char *code, int size, int installation)
{
    /* The letter, the version and a unit's name. */
    static char seen[256];
    uintn n = sizeof(seen) - 1;
    u32 attributes;
    char letter[2] = { installation ? 'E' : 'A', 0 };
    const char *version = "";
    if (!installation) {
        if (ERROR(st->rt->get_variable(u"RougeStartFailed", &rouge_guid, &attributes, &n, seen)))
            n = 0;
        seen[n] = 0;
        if (seen[0] >= 'A' && seen[0] <= 'Z') {
            /* What was written down, and no other version's number. */
            letter[0] = seen[0];
            if (seen[1] == ' ' && seen[2] >= '0' && seen[2] <= '9')
                version = seen + 2;
        } else if (entry_count) {
            version = entries[0].version;
        }
    }
    code[0] = 0;
    append(code, size, letter);
    if (*version)
        append(code, size, "-");
    for (int i = 0; i < 24 && version[i]; i++) {
        char c = version[i], one[2] = { c, 0 };
        if (!((c >= '0' && c <= '9') || (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z')
              || c == '.' || c == '-'))
            break;
        append(code, size, one);
    }
}

static void record(int installation, const char *code, const char *chosen)
{
    char text[96] = "";
    append(text, sizeof(text), installation ? "installation " : "cannot-start ");
    append(text, sizeof(text), code);
    if (chosen) {
        append(text, sizeof(text), " chose ");
        append(text, sizeof(text), chosen);
    }
    st->rt->set_variable(u"RougeStartScreen", &rouge_guid, VARIABLE_KEPT,
                         (uintn)length(text), text);
}

static void one_shot(const char *id)
{
    c16 wide[128];
    int n = 0;
    while (id[n] && n < 127) {
        wide[n] = (u8)id[n];
        n++;
    }
    wide[n] = 0;
    st->rt->set_variable(u"LoaderEntryOneShot", &loader_guid, VARIABLE_KEPT,
                         (uintn)(n + 1) * 2, wide);
}

/* The screen's menu: its choices, and where each is: a text row, or pixels. */
static int choices[4], choice_rows[4], choice_count;
static const char *labels[4];
static int menu_x, menu_width, menu_inset;

static void draw_choice(int i, int selected)
{
    if (screen) {
        draw_line(body, labels[i], menu_x, choice_rows[i], menu_width, menu_inset,
                  selected ? ON_BAR : TEXT, selected ? BAR : BLACK,
                  selected ? body->line / 4 : 0);
        return;
    }
    char line[80] = "";
    append(line, sizeof(line), selected ? "  > " : "    ");
    append(line, sizeof(line), labels[i]);
    st->out->set_position(st->out, 0, (uintn)choice_rows[i]);
    print(line);
}

/* The firmware's plain text. Returns the row after the last. */
static int show_text(const struct row *words, const char *code)
{
    st->out->set_attribute(st->out, 0x0f);
    st->out->clear(st->out);
    st->out->enable_cursor(st->out, 0);
    int row = 1;
    print("\r\n");
    for (const struct row *w = words; w->text; w++) {
        char line[80];
        if (w->choice == TRY_EARLIER && entry_count < 2)
            continue;
        fill(line, sizeof(line), w->text, code);
        if (w->choice && choice_count < 4) {
            choices[choice_count] = w->choice;
            choice_rows[choice_count] = row;
            labels[choice_count] = w->text;
            draw_choice(choice_count, choice_count == 0);
            choice_count++;
        } else {
            print(line);
        }
        print("\r\n");
        row++;
    }
    return row;
}

/* The height of the text block, and its width in *width. */
static int measure(const struct row *words, const char *code, int *width)
{
    int height = 0, pad = body->line / 2;
    *width = 0;
    for (const struct row *w = words; w->text; w++) {
        char line[96];
        if (w->choice == TRY_EARLIER && entry_count < 2)
            continue;
        const struct face *f = w == words ? heading : body;
        fill(line, sizeof(line), w->text, code);
        int n = text_width(f, line) + 2 * pad;
        if (n > *width)
            *width = n;
        height += *line ? f->line : f->line * 6 / 10;
    }
    return height;
}

/*
 * One block in the middle of the screen: the words, and the code to their
 * right, or under them on a narrow screen. The sizes follow the screen's
 * height. Returns 0, having drawn nothing, where that cannot be done.
 */
static int show_graphics(const struct row *words, const char *code, const char *url)
{
    struct graphics *g = 0;
    if (ERROR(st->bs->locate_protocol(&graphics_protocol, 0, (void **)&g)) || !g
        || !g->mode || !g->mode->info)
        return 0;
    int width = (int)g->mode->info->width, height = (int)g->mode->info->height;
    int size = height < 900 ? 0 : height < 1300 ? 1 : height < 1900 ? 2 : 3;
    int has_code = qr_make(url);
    int tw, th, module, side, stacked;

    /* The size for this height, or a smaller one where the words do not fit. */
    for (;; size--) {
        if (size < 0)
            return 0;
        body = &faces[size][0];
        heading = &faces[size][1];
        th = measure(words, code, &tw);
        int room = body->line;
        if (tw + 2 * room > width || th + 2 * room > height)
            continue;
        module = height / 150 > 2 ? height / 150 : 2;
        side = has_code ? (QR + 8) * module : 0;
        stacked = has_code && tw + 3 * body->line + side + 2 * room > width;
        if (stacked) {
            int free = height - th - 3 * body->line;
            if (module > free / (QR + 8))
                module = free / (QR + 8);
            if (module > (width - 2 * room) / (QR + 8))
                module = (width - 2 * room) / (QR + 8);
            if (module < 3) {
                if (size)
                    continue;
                has_code = 0;
                stacked = 0;
            }
            side = has_code ? (QR + 8) * module : 0;
        }
        break;
    }
    /* The canvas holds a line of text, or a corner of the code's square. */
    uintn pixels = (uintn)tw * (uintn)heading->line;
    if (has_code && pixels < (uintn)(4 * module * module))
        pixels = (uintn)(4 * module * module);
    void *memory = 0;
    if (ERROR(st->bs->allocate_pool(2, pixels * 4, &memory)))
        return 0;
    canvas = memory;
    screen = g;

    int gutter = has_code && !stacked ? 3 * body->line : 0;
    int x, y, qr_x, qr_y;
    if (stacked) {
        int all = th + body->line + side;
        x = (width - tw) / 2;
        y = (height - all) / 2;
        qr_x = (width - side) / 2;
        qr_y = y + th + body->line;
    } else {
        int tall = th > side ? th : side;
        x = (width - tw - gutter - side) / 2;
        y = (height - tall) / 2 + (tall - th) / 2;
        qr_x = x + tw + gutter;
        qr_y = (height - tall) / 2 + (tall - side) / 2;
    }

    st->out->clear(st->out);
    st->out->enable_cursor(st->out, 0);
    /* Firmware that cannot draw: the text screen. */
    if (ERROR(fill_rect(BLACK, 0, 0, width, height))) {
        screen = 0;
        return 0;
    }
    menu_x = x;
    menu_width = tw;
    menu_inset = body->line / 2;
    for (const struct row *w = words; w->text; w++) {
        char line[96];
        if (w->choice == TRY_EARLIER && entry_count < 2)
            continue;
        const struct face *f = w == words ? heading : body;
        fill(line, sizeof(line), w->text, code);
        if (w->choice && choice_count < 4) {
            choices[choice_count] = w->choice;
            choice_rows[choice_count] = y;
            labels[choice_count] = w->text;
            draw_choice(choice_count, choice_count == 0);
            choice_count++;
        } else if (*line) {
            draw_line(f, line, x, y, tw, menu_inset, w == words ? WHITE : TEXT, BLACK, 0);
        }
        y += *line ? f->line : f->line * 6 / 10;
    }
    if (has_code)
        qr_draw(qr_x, qr_y, module);
    return 1;
}

status efi_main(handle image, struct system_table *system)
{
    st = system;
    struct loaded_image *self = 0;
    int installation = 0, wait = WAIT_SECONDS, asked = 0;

    /* The firmware restarts a boot program after 5 minutes unless told not to. */
    st->bs->set_watchdog(0, 0, 0, 0);
    if (!ERROR(st->bs->handle_protocol(image, &loaded_image_protocol, (void **)&self))) {
        static c16 words_file[64];
        u32 file_size = read_words(self->device, words_file, 64);
        installation = word_in(self->options, self->options_size, "installation", 0)
            || word_in(words_file, file_size, "installation", 0);
        if ((word_in(self->options, self->options_size, "wait=", &asked)
             || word_in(words_file, file_size, "wait=", &asked))
            && asked > 0 && asked < WAIT_SECONDS)
            wait = asked;
        read_entries(self->device);
    }

    char code[40], url[128] = "https://";
    make_code(code, sizeof(code), installation);
    append(url, sizeof(url), ADDRESS);
    append(url, sizeof(url), "?code=");
    append(url, sizeof(url), code);

    /* Drop what was typed before; what is typed while the screen is drawn
     * counts. */
    st->in->reset(st->in, 0);
    const struct row *words = installation ? words_installation : words_cannot_start;
    int row = 0;
    if (!show_graphics(words, code, url))
        row = show_text(words, code);
    record(installation, code, 0);
    /* A person who tries again from here, on a computer that cannot count a
     * start on its partition, comes back after one failure. */
    st->rt->set_variable(u"RougeStartRetries", &rouge_guid, VARIABLE_KEPT, 1, "2");

    /* The timer first: keys that cannot be read do not hold off the end. */
    event events[2];
    int timed = !ERROR(st->bs->create_event(0x80000000u, 0, 0, 0, &events[0]))
        && !ERROR(st->bs->set_timer(events[0], 2, (u64)wait * 10000000ull));
    events[timed] = st->in->wait_for_key;

    int selected = 0, chosen = TURN_OFF;
    const char *said = "nothing";
    for (int failed = 0; failed < 100;) {
        uintn which = 0;
        struct key key;
        if (ERROR(st->bs->wait_for_event((uintn)timed + 1, events, &which)) || (timed && which == 0))
            break;
        if (ERROR(st->in->read(st->in, &key))) {
            failed++;
            continue;
        }
        failed = 0;
        if (timed)
            st->bs->set_timer(events[0], 2, (u64)wait * 10000000ull);
        int next = selected;
        if (key.scan == 1 && selected > 0)
            next--;
        else if (key.scan == 2 && selected < choice_count - 1)
            next++;
        else if (key.ch == '\r' && choice_count) {
            chosen = choices[selected];
            said = chosen == TRY_AGAIN ? "try-again" : chosen == TRY_EARLIER ? "try-earlier"
                   : chosen == RESTART ? "restart" : "turn-off";
            break;
        }
        if (next != selected) {
            draw_choice(selected, 0);
            selected = next;
            draw_choice(selected, 1);
        }
    }

    record(installation, code, said);
    if (!screen) {
        st->out->set_position(st->out, 0, (uintn)row);
        print("\r\n");
    }
    if (chosen == TURN_OFF) {
        st->rt->reset_system(2, 0, 0, 0);
        /* Never on into the restart. */
        for (;;)
            ;
    }
    if (chosen == TRY_AGAIN && entry_count)
        one_shot(entries[0].id);
    if (chosen == TRY_EARLIER)
        one_shot(entries[1].id);
    st->rt->reset_system(0, 0, 0, 0);
    return 0;
}
