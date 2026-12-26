/*
 * The letters of the screen (cannot-start.c), rasterised at build time from
 * the desktop's font with FreeType. Runs on the build machine only.
 *
 *   glyphs FONT CHARS OUT
 *
 * CHARS is generate.py's chars.txt. Writes OUT, a header: for each screen
 * size a body face and a heading face, each glyph's coverage in 16 steps,
 * run-length packed: one byte is a step (high four bits) and a count of 1 to
 * 16 (low four bits, less one).
 */
#include <ft2build.h>
#include FT_FREETYPE_H
#include FT_MULTIPLE_MASTERS_H
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* The body's and the heading's size in pixels, for screens about 768, 1080,
 * 1600 and 2160 pixels high (the program's face_for()). */
static const int sizes[4][2] = { { 17, 30 }, { 23, 42 }, { 34, 62 }, { 46, 84 } };

static unsigned char data[1 << 21];
static int used;

static void fail(const char *why)
{
    fprintf(stderr, "glyphs: %s\n", why);
    exit(1);
}

static void set_axes(FT_Library library, FT_Face face, int weight, int size)
{
    FT_MM_Var *mm;
    FT_Fixed at[16];
    if (FT_Get_MM_Var(face, &mm) || mm->num_axis > 16)
        fail("not a variable font");
    for (unsigned i = 0; i < mm->num_axis; i++) {
        at[i] = mm->axis[i].def;
        if (mm->axis[i].tag == FT_MAKE_TAG('w', 'g', 'h', 't'))
            at[i] = (FT_Fixed)weight << 16;
        if (mm->axis[i].tag == FT_MAKE_TAG('o', 'p', 's', 'z')) {
            at[i] = (FT_Fixed)size << 16;
            if (at[i] < mm->axis[i].minimum)
                at[i] = mm->axis[i].minimum;
            if (at[i] > mm->axis[i].maximum)
                at[i] = mm->axis[i].maximum;
        }
    }
    if (FT_Set_Var_Design_Coordinates(face, mm->num_axis, at))
        fail("cannot set the font's axes");
    FT_Done_MM_Var(library, mm);
}

static void pack(const FT_Bitmap *b)
{
    int step = -1, run = 0;
    for (unsigned y = 0; y < b->rows; y++)
        for (unsigned x = 0; x < b->width; x++) {
            int s = (b->buffer[(int)y * b->pitch + (int)x] + 8) / 17;
            if (s == step && run < 16) {
                run++;
                continue;
            }
            if (run)
                data[used++] = (unsigned char)(step << 4 | (run - 1));
            if (used > (int)sizeof(data) - 2)
                fail("too much data");
            step = s;
            run = 1;
        }
    if (run)
        data[used++] = (unsigned char)(step << 4 | (run - 1));
}

int main(int argc, char **argv)
{
    static char chars[2][256];
    if (argc != 4)
        fail("usage: glyphs FONT CHARS OUT");
    FILE *in = fopen(argv[2], "r");
    for (int i = 0; i < 2; i++) {
        if (!in || !fgets(chars[i], sizeof(chars[i]), in))
            fail("cannot read the characters");
        chars[i][strcspn(chars[i], "\n")] = 0;
    }
    fclose(in);
    FT_Library library;
    FT_Face face;
    if (FT_Init_FreeType(&library) || FT_New_Face(library, argv[1], 0, &face))
        fail("cannot open the font");
    FILE *out = fopen(argv[3], "w");
    if (!out)
        fail("cannot write");
    fprintf(out, "/* Written by glyphs.c. */\n");
    for (int s = 0; s < 4; s++)
        for (int f = 0; f < 2; f++) {
            int px = sizes[s][f], count = 0;
            set_axes(library, face, f ? 600 : 400, px);
            if (FT_Set_Pixel_Sizes(face, 0, (FT_UInt)px))
                fail("cannot set the size");
            fprintf(out, "static const struct glyph glyphs_%d_%d[] = {\n", s, f);
            for (const char *c = chars[f]; *c; c++, count++) {
                if (FT_Load_Char(face, (unsigned char)*c, FT_LOAD_TARGET_LIGHT)
                    || FT_Render_Glyph(face->glyph, FT_RENDER_MODE_LIGHT))
                    fail("cannot render a character");
                FT_GlyphSlot g = face->glyph;
                /* The advance unhinted, in 64ths of a pixel. */
                fprintf(out, "    { %d, %ld, %d, %d, %u, %u, %d },\n", used,
                        (long)(g->linearHoriAdvance >> 10), g->bitmap_left, g->bitmap_top,
                        g->bitmap.width, g->bitmap.rows, *c);
                pack(&g->bitmap);
            }
            int ascent = (int)(face->size->metrics.ascender >> 6);
            int descent = (int)(-face->size->metrics.descender >> 6);
            int line = px * (f ? 13 : 15) / 10;
            fprintf(out, "};\n#define FACE_%d_%d { %d, %d, %d, glyphs_%d_%d }\n", s, f,
                    (line - ascent - descent) / 2 + ascent, line, count, s, f);
        }
    fprintf(out, "static const struct face faces[4][2] = {\n");
    for (int s = 0; s < 4; s++)
        fprintf(out, "    { FACE_%d_0, FACE_%d_1 },\n", s, s);
    fprintf(out, "};\nstatic const u8 glyph_data[] = {");
    for (int i = 0; i < used; i++)
        fprintf(out, "%s%u,", i % 24 ? "" : "\n    ", data[i]);
    fprintf(out, "\n};\n");
    return fclose(out) ? 1 : 0;
}
