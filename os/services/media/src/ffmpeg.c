// SPDX-License-Identifier: GPL-3.0-only
// The one part of rouge-media that knows FFmpeg's structures, so that src/ffmpeg.rs
// declares none of them. Every call of the library has its result looked at.
#include <libavcodec/avcodec.h>
#include <libavutil/avutil.h>
#include <libavutil/frame.h>
#include <libavutil/log.h>
#include <libavutil/pixdesc.h>
#include <stdatomic.h>
#include <stdint.h>
#include <string.h>

// What a call says (src/ffmpeg.rs holds the same numbers).
enum { OK = 0, AGAIN = 1, END = 2, DAMAGED = 3, UNSUPPORTED = 4, FATAL = -1 };
// Why UNSUPPORTED (the protocol's Reason).
enum { PROFILE = 2, SIZE = 3 };

typedef struct {
    int width, height, format, matrix, range, transfer;
    int64_t pts;
    uint64_t layout;
    int damaged, primaries, interlaced;
    const uint8_t *data[8];
    int linesize[8];
    int samples, channels, rate;
} MediaFrame;

typedef struct {
    AVCodecContext *context;
    AVFrame *frame;
    AVPacket *packet;
    int is_video;
    int long_side, short_side;
    // Set by get_format, which the decoder's own threads may call.
    atomic_int refused;
} MediaDecoder;

// Judged at every change of what the stream says of itself, before the
// decoder makes room for pictures of it.
static enum AVPixelFormat choose(AVCodecContext *context, const enum AVPixelFormat *formats) {
    MediaDecoder *d = context->opaque;
    int w = context->width, h = context->height, cw = context->coded_width, ch = context->coded_height;
    int big = w > h ? w : h, small = w > h ? h : w;
    int coded_big = cw > ch ? cw : ch, coded_small = cw > ch ? ch : cw;
    // Coded sides are the shown ones rounded up to a block, 64 at the most.
    if (big > d->long_side || small > d->short_side || coded_big > d->long_side + 64 || coded_small > d->short_side + 64) {
        atomic_store(&d->refused, SIZE);
        return AV_PIX_FMT_NONE;
    }
    for (int i = 0; formats[i] != AV_PIX_FMT_NONE; i++) {
        if (formats[i] == AV_PIX_FMT_YUV420P || formats[i] == AV_PIX_FMT_YUVJ420P || formats[i] == AV_PIX_FMT_YUV420P10LE)
            return formats[i];
    }
    atomic_store(&d->refused, PROFILE);
    return AV_PIX_FMT_NONE;
}

void media_free(MediaDecoder *d) {
    if (!d)
        return;
    av_frame_free(&d->frame);
    av_packet_free(&d->packet);
    avcodec_free_context(&d->context);
    av_free(d);
}

// name: "h264", "hevc" or "aac". NULL: the library did not open it.
MediaDecoder *media_open(const char *name, const uint8_t *config, size_t config_size, int threads, int long_side, int short_side) {
    // The library's own lines could name what the stream holds: none.
    av_log_set_level(AV_LOG_QUIET);
    const AVCodec *codec = avcodec_find_decoder_by_name(name);
    if (!codec || config_size > (1 << 20))
        return NULL;
    MediaDecoder *d = av_mallocz(sizeof *d);
    if (!d)
        return NULL;
    atomic_init(&d->refused, 0);
    d->long_side = long_side;
    d->short_side = short_side;
    d->is_video = codec->type == AVMEDIA_TYPE_VIDEO;
    d->context = avcodec_alloc_context3(codec);
    d->frame = av_frame_alloc();
    d->packet = av_packet_alloc();
    if (!d->context || !d->frame || !d->packet)
        goto fail;
    d->context->opaque = d;
    d->context->thread_count = threads;
    // A bound for what get_format does not see first.
    d->context->max_pixels = 8192 * 8192;
    if (d->is_video)
        d->context->get_format = choose;
    // For sound, as the stream says, by the standard: without this the library
    // takes AAC's channel configuration 7 for another layout than it names. Not
    // for pictures, where it makes H.264 hold many back.
    if (!d->is_video)
        d->context->strict_std_compliance = FF_COMPLIANCE_STRICT;
    if (config_size) {
        d->context->extradata = av_mallocz(config_size + AV_INPUT_BUFFER_PADDING_SIZE);
        if (!d->context->extradata)
            goto fail;
        memcpy(d->context->extradata, config, config_size);
        d->context->extradata_size = config_size;
    }
    if (avcodec_open2(d->context, codec, NULL) < 0)
        goto fail;
    return d;
fail:
    media_free(d);
    return NULL;
}

static int judge(MediaDecoder *d, int error, int *reason) {
    int refused = atomic_load(&d->refused);
    if (refused) {
        *reason = refused;
        return UNSUPPORTED;
    }
    if (error >= 0)
        return OK;
    if (error == AVERROR(EAGAIN))
        return AGAIN;
    if (error == AVERROR_EOF)
        return END;
    if (error == AVERROR(ENOMEM))
        return FATAL;
    return DAMAGED;
}

int media_send(MediaDecoder *d, const uint8_t *data, size_t size, int64_t pts, int *reason) {
    if (size > INT32_MAX - AV_INPUT_BUFFER_PADDING_SIZE || av_new_packet(d->packet, size) < 0)
        return FATAL;
    memcpy(d->packet->data, data, size);
    d->packet->pts = pts;
    int result = avcodec_send_packet(d->context, d->packet);
    av_packet_unref(d->packet);
    return judge(d, result, reason);
}

int media_drain(MediaDecoder *d, int *reason) {
    return judge(d, avcodec_send_packet(d->context, NULL), reason);
}

// Fills `out` with the next picture or sound. Its data stays until the next
// call of media_receive, media_flush or media_free.
int media_receive(MediaDecoder *d, MediaFrame *out, int *reason) {
    av_frame_unref(d->frame);
    int result = judge(d, avcodec_receive_frame(d->context, d->frame), reason);
    if (result != OK)
        return result;
    AVFrame *f = d->frame;
    memset(out, 0, sizeof *out);
    // The client's own number, never the library's best guess of a time. Its
    // "none" is the same number as the protocol's.
    out->pts = f->pts;
    out->damaged = (f->flags & AV_FRAME_FLAG_CORRUPT) || f->decode_error_flags;
    if (d->is_video) {
        if (f->format == AV_PIX_FMT_YUV420P || f->format == AV_PIX_FMT_YUVJ420P)
            out->format = 1;
        else if (f->format == AV_PIX_FMT_YUV420P10LE)
            out->format = 2;
        else {
            *reason = PROFILE;
            return UNSUPPORTED;
        }
        int big = f->width > f->height ? f->width : f->height, small = f->width > f->height ? f->height : f->width;
        if (f->width <= 0 || f->height <= 0 || big > d->long_side || small > d->short_side) {
            *reason = SIZE;
            return UNSUPPORTED;
        }
        out->width = f->width;
        out->height = f->height;
        out->matrix = f->colorspace;
        out->range = f->format == AV_PIX_FMT_YUVJ420P ? AVCOL_RANGE_JPEG : f->color_range;
        out->transfer = f->color_trc;
        out->primaries = f->color_primaries;
        if (f->flags & AV_FRAME_FLAG_INTERLACED)
            out->interlaced = f->flags & AV_FRAME_FLAG_TOP_FIELD_FIRST ? 1 : 2;
        for (int i = 0; i < 3; i++) {
            if (!f->data[i] || f->linesize[i] <= 0)
                return FATAL;
            out->data[i] = f->data[i];
            out->linesize[i] = f->linesize[i];
        }
    } else {
        int channels = f->ch_layout.nb_channels;
        if (f->format != AV_SAMPLE_FMT_FLTP || channels < 1 || channels > 8 || f->sample_rate < 1 || f->sample_rate > 192000 ||
            f->nb_samples < 1 || f->nb_samples > 8192) {
            *reason = PROFILE;
            return UNSUPPORTED;
        }
        out->samples = f->nb_samples;
        out->channels = channels;
        out->rate = f->sample_rate;
        // The library's native order is the order of the bits of its mask, and
        // its first 18 bits are WAVE's positions. Any other layout: not known.
        if (f->ch_layout.order == AV_CHANNEL_ORDER_NATIVE && !(f->ch_layout.u.mask >> 18))
            out->layout = f->ch_layout.u.mask;
        for (int i = 0; i < channels; i++) {
            if (!f->extended_data[i])
                return FATAL;
            out->data[i] = f->extended_data[i];
        }
    }
    return OK;
}

// Forgets all that was sent: the next packet is a new beginning.
void media_flush(MediaDecoder *d) {
    av_frame_unref(d->frame);
    avcodec_flush_buffers(d->context);
    // With the decoder's threads at rest: what follows is judged anew.
    atomic_store(&d->refused, 0);
}
