// SPDX-License-Identifier: GPL-3.0-only
// What the element services/media/ffmpeg.bst asks of the library it built
// (T2628): the LGPL, and exactly the decoders h264, hevc and aac.
#include <libavcodec/avcodec.h>
#include <libavcodec/bsf.h>
#include <libavutil/avutil.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    int bad = 0, seen = 0;
    const char *const want[] = {"h264", "hevc", "aac"};
    const AVCodec *codec;
    void *at = NULL;
    while ((codec = av_codec_iterate(&at))) {
        int i;
        for (i = 0; i < 3 && strcmp(codec->name, want[i]); i++) {
        }
        if (i == 3 || !av_codec_is_decoder(codec)) {
            printf("not wanted in the library: %s\n", codec->name);
            bad = 1;
        } else {
            seen |= 1 << i;
        }
    }
    if (seen != 7) {
        printf("a decoder is missing (bits %d of 7)\n", seen);
        bad = 1;
    }
    at = NULL;
    const AVBitStreamFilter *filter;
    while ((filter = av_bsf_iterate(&at)))
        printf("note: bitstream filter %s\n", filter->name);
    // The licence that configure gave each library.
    const char *const licenses[] = {avcodec_license(), avutil_license()};
    for (int i = 0; i < 2; i++) {
        if (strcmp(licenses[i], "LGPL version 2.1 or later")) {
            printf("licence: %s\n", licenses[i]);
            bad = 1;
        }
    }
    const char *configuration = avcodec_configuration();
    if (strstr(configuration, "--enable-gpl") || strstr(configuration, "--enable-nonfree") || strstr(configuration, "--enable-version3")) {
        printf("configured: %s\n", configuration);
        bad = 1;
    }
    if (!bad)
        printf("ffmpeg %s: h264, hevc and aac, %s\n", av_version_info(), avcodec_license());
    return bad;
}
