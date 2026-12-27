/* T2131, a trial that never lands: the picture process.   picture LINE CONNECTION
 *
 * Both are numbers of inherited file descriptors: the line to the compositor (line.h), and a connection to PipeWire
 * that somebody else opened. It makes one stream, hands the compositor's buffers to the app that reads it, and never
 * opens a graphics card. It ends with the line. How a picture ends is not decided here. */
#include "line.h"
#include <errno.h>
#include <pipewire/pipewire.h>
#include <spa/param/buffers.h>
#include <spa/param/video/format-utils.h>
#include <spa/pod/builder.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

#define FOURCC(a, b, c, d) ((uint32_t)(a) | (uint32_t)(b) << 8 | (uint32_t)(c) << 16 | (uint32_t)(d) << 24)

struct made {
  int fd[PLANES_MAX];
  uint32_t offset[PLANES_MAX], stride[PLANES_MAX];
  struct pw_buffer *given; /* the stream's own for it, while an app reads */
  int is_ours;             /* given back by the app, or never handed over */
};

struct picture {
  struct pw_main_loop *loop;
  struct pw_stream *stream;
  int line;
  uint32_t width, height, rate;
  uint32_t n_layouts;
  struct { uint32_t fourcc; uint64_t modifier; } layouts[LINE_WORDS / 3];
  /* What the compositor made. count = 0: nothing yet. */
  struct made made[BUFFERS_MADE];
  uint32_t count, planes, is_card, fourcc;
  uint64_t modifier;
  uint64_t seq;
  int is_said;
  struct spa_source *timer;
};

static void die(const char *what) {
  fprintf(stderr, "picture: %s: %s\n", what, strerror(errno));
  exit(1);
}

static void tell(struct picture *p, const uint32_t *words, size_t n) {
  /* A compositor that has gone is seen by its line's end; one that does not read has a fault. */
  if (send(p->line, words, n * 4, MSG_NOSIGNAL | MSG_DONTWAIT) < 0 && errno != EPIPE && errno != ECONNRESET) die("the line");
}

static enum spa_video_format spa_of(uint32_t fourcc) {
  switch (fourcc) {
  case FOURCC('X', 'R', '2', '4'): return SPA_VIDEO_FORMAT_BGRx;
  case FOURCC('A', 'R', '2', '4'): return SPA_VIDEO_FORMAT_BGRA;
  case FOURCC('X', 'B', '2', '4'): return SPA_VIDEO_FORMAT_RGBx;
  case FOURCC('A', 'B', '2', '4'): return SPA_VIDEO_FORMAT_RGBA;
  default: return SPA_VIDEO_FORMAT_UNKNOWN;
  }
}
static uint32_t fourcc_of(enum spa_video_format f) {
  static const char known[4][5] = {"XR24", "AR24", "XB24", "AB24"};
  for (int i = 0; i < 4; i++) {
    uint32_t c = FOURCC(known[i][0], known[i][1], known[i][2], known[i][3]);
    if (spa_of(c) == f) return c;
  }
  return 0;
}

/* One entry of the list of formats. modifiers: none for plain memory; one that is settled; or a choice, which the app
 * narrows and does not settle. */
static const struct spa_pod *format(struct picture *p, struct spa_pod_builder *b, uint32_t fourcc, const uint64_t *modifiers, int n, int is_settled) {
  struct spa_pod_frame f, c;
  spa_pod_builder_push_object(b, &f, SPA_TYPE_OBJECT_Format, SPA_PARAM_EnumFormat);
  spa_pod_builder_add(b, SPA_FORMAT_mediaType, SPA_POD_Id(SPA_MEDIA_TYPE_video), SPA_FORMAT_mediaSubtype, SPA_POD_Id(SPA_MEDIA_SUBTYPE_raw),
      SPA_FORMAT_VIDEO_format, SPA_POD_Id(spa_of(fourcc)), 0);
  if (n && is_settled) {
    spa_pod_builder_prop(b, SPA_FORMAT_VIDEO_modifier, SPA_POD_PROP_FLAG_MANDATORY);
    spa_pod_builder_long(b, (int64_t)modifiers[0]);
  } else if (n) {
    spa_pod_builder_prop(b, SPA_FORMAT_VIDEO_modifier, SPA_POD_PROP_FLAG_MANDATORY | SPA_POD_PROP_FLAG_DONT_FIXATE);
    spa_pod_builder_push_choice(b, &c, SPA_CHOICE_Enum, 0);
    spa_pod_builder_long(b, (int64_t)modifiers[0]); /* the one preferred, then all */
    for (int i = 0; i < n; i++) spa_pod_builder_long(b, (int64_t)modifiers[i]);
    spa_pod_builder_pop(b, &c);
  }
  spa_pod_builder_add(b, SPA_FORMAT_VIDEO_size, SPA_POD_Rectangle(&SPA_RECTANGLE(p->width, p->height)),
      SPA_FORMAT_VIDEO_framerate, SPA_POD_Fraction(&SPA_FRACTION(0, 1)),
      SPA_FORMAT_VIDEO_maxFramerate, SPA_POD_CHOICE_RANGE_Fraction(&SPA_FRACTION(p->rate, 1), &SPA_FRACTION(1, 1), &SPA_FRACTION(p->rate, 1)), 0);
  return spa_pod_builder_pop(b, &f);
}

/* Every format that can be drawn: the settled one first, if there is one, then the choices, then plain memory. Plain
 * memory alone, once the compositor could make nothing else for this app. */
static uint32_t formats(struct picture *p, struct spa_pod_builder *b, const struct spa_pod **out, uint32_t max) {
  uint32_t n = 0;
  if (p->count && p->is_card) out[n++] = format(p, b, p->fourcc, &p->modifier, 1, 1);
  for (uint32_t i = 0; i < p->n_layouts && n + 2 < max && !(p->count && !p->is_card);) {
    uint64_t of_it[LINE_WORDS / 3];
    uint32_t fourcc = p->layouts[i].fourcc;
    int m = 0;
    for (; i < p->n_layouts && p->layouts[i].fourcc == fourcc; i++) of_it[m++] = p->layouts[i].modifier;
    out[n++] = format(p, b, fourcc, of_it, m, 0);
  }
  out[n++] = format(p, b, FOURCC('X', 'R', '2', '4'), NULL, 0, 0);
  return n;
}

static void offer(struct picture *p, int is_first) {
  static uint8_t mem[65536];
  const struct spa_pod *params[16];
  struct spa_pod_builder b = SPA_POD_BUILDER_INIT(mem, sizeof(mem));
  uint32_t n = formats(p, &b, params, 16);
  int r = is_first ? pw_stream_connect(p->stream, PW_DIRECTION_OUTPUT, PW_ID_ANY, PW_STREAM_FLAG_DRIVER | PW_STREAM_FLAG_ALLOC_BUFFERS, params, n)
                   : pw_stream_update_params(p->stream, params, n);
  if (r < 0) { errno = -r; die("offering the formats"); }
}

/* The app has gone or takes another format: the compositor's buffers are let go; it keeps its own. */
static void let_go(struct picture *p) {
  for (uint32_t i = 0; i < p->count; i++)
    for (uint32_t k = 0; k < p->planes; k++) close(p->made[i].fd[k]);
  p->count = 0;
}

static uint32_t take(struct picture *p, int flags);

static void on_param(void *d, uint32_t id, const struct spa_pod *param) {
  struct picture *p = d;
  struct spa_video_info_raw info = {0};
  if (id != SPA_PARAM_Format || !param) return;
  if (spa_format_video_raw_parse(param, &info) < 0) return;
  uint32_t fourcc = fourcc_of(info.format);
  const struct spa_pod_prop *mod = spa_pod_find_prop(param, NULL, SPA_FORMAT_VIDEO_modifier);
  int is_open = mod && (mod->flags & SPA_POD_PROP_FLAG_DONT_FIXATE);
  int is_made = p->count && (mod ? p->is_card && !is_open && p->modifier == info.modifier : !p->is_card);
  if (!is_made) {
    /* What the app can read of the layouts offered: the compositor tests, settles and makes. An app that knows one
     * layout alone has settled it by that already. */
    uint32_t words[LINE_WORDS] = {LAYOUT, fourcc, 0};
    if (is_open) {
      uint32_t n, choice;
      const struct spa_pod *values = spa_pod_get_values(&mod->value, &n, &choice);
      const uint64_t *m = SPA_POD_BODY(values);
      for (uint32_t i = choice == SPA_CHOICE_None ? 0 : 1; i < n && words[2] < 400; i++) {
        words[3 + 2 * words[2]] = (uint32_t)m[i];
        words[4 + 2 * words[2]] = (uint32_t)(m[i] >> 32);
        words[2]++;
      }
    } else if (mod) {
      words[2] = 1, words[3] = (uint32_t)info.modifier, words[4] = (uint32_t)(info.modifier >> 32);
    }
    let_go(p);
    tell(p, words, 3 + 2 * words[2]);
    /* The one place that waits for the compositor: PipeWire goes on by itself once this returns. */
    for (uint32_t was; (was = take(p, 0)) != BUFFERS;)
      if (!was) return;
    /* Not what the app has now: settled, or plain memory alone, it comes back here with that. */
    if (is_open || (mod && !p->is_card)) { offer(p, 0); return; }
  }
  uint8_t mem[1024];
  struct spa_pod_builder b = SPA_POD_BUILDER_INIT(mem, sizeof(mem));
  const struct spa_pod *params[3];
  params[0] = spa_pod_builder_add_object(&b, SPA_TYPE_OBJECT_ParamBuffers, SPA_PARAM_Buffers,
      SPA_PARAM_BUFFERS_buffers, SPA_POD_Int(p->count),
      SPA_PARAM_BUFFERS_blocks, SPA_POD_Int(p->planes),
      SPA_PARAM_BUFFERS_size, SPA_POD_Int(p->made[0].stride[0] * p->height),
      SPA_PARAM_BUFFERS_stride, SPA_POD_Int(p->made[0].stride[0]),
      SPA_PARAM_BUFFERS_dataType, SPA_POD_CHOICE_FLAGS_Int(1 << (p->is_card ? SPA_DATA_DmaBuf : SPA_DATA_MemFd)));
  params[1] = spa_pod_builder_add_object(&b, SPA_TYPE_OBJECT_ParamMeta, SPA_PARAM_Meta,
      SPA_PARAM_META_type, SPA_POD_Id(SPA_META_Header), SPA_PARAM_META_size, SPA_POD_Int(sizeof(struct spa_meta_header)));
  params[2] = spa_pod_builder_add_object(&b, SPA_TYPE_OBJECT_ParamMeta, SPA_PARAM_Meta,
      SPA_PARAM_META_type, SPA_POD_Id(SPA_META_VideoDamage),
      SPA_PARAM_META_size, SPA_POD_CHOICE_RANGE_Int(sizeof(struct spa_meta_region) * RECTS_MAX, sizeof(struct spa_meta_region), sizeof(struct spa_meta_region) * RECTS_MAX));
  pw_stream_update_params(p->stream, params, 3);
}

/* The stream wants a buffer: one of those that the compositor made. */
static void on_add(void *d, struct pw_buffer *b) {
  struct picture *p = d;
  for (uint32_t i = 0; i < p->count; i++) {
    struct made *m = &p->made[i];
    if (m->given) continue;
    m->given = b;
    m->is_ours = 0;
    b->user_data = m;
    for (uint32_t k = 0; k < p->planes && k < b->buffer->n_datas; k++) {
      struct spa_data *s = &b->buffer->datas[k];
      s->type = p->is_card ? SPA_DATA_DmaBuf : SPA_DATA_MemFd;
      s->flags = p->is_card ? SPA_DATA_FLAG_READABLE : SPA_DATA_FLAG_READABLE | SPA_DATA_FLAG_MAPPABLE;
      s->fd = m->fd[k];
      s->mapoffset = 0;
      s->maxsize = m->offset[k] + m->stride[k] * p->height;
      s->data = NULL;
      s->chunk->offset = m->offset[k];
      s->chunk->stride = (int32_t)m->stride[k];
      s->chunk->size = m->stride[k] * p->height;
      s->chunk->flags = 0;
    }
    return;
  }
  fprintf(stderr, "picture: more buffers asked for than were made\n");
}
static void on_remove(void *d, struct pw_buffer *b) {
  struct made *m = b->user_data;
  if (m) m->given = NULL;
}

/* What the app has given back is the compositor's again. */
static void on_process(void *d) {
  struct picture *p = d;
  struct pw_buffer *b;
  while ((b = pw_stream_dequeue_buffer(p->stream))) {
    struct made *m = b->user_data;
    if (!m) continue;
    m->is_ours = 1;
    tell(p, (uint32_t[]){FREE, (uint32_t)(m - p->made)}, 2);
  }
}

/* An app that was slow has every buffer. It gives them back without a word, we look when a round begins, and only
 * pictures begin one: with none left to draw into, that would be never. So then it is looked for at the pictures' own
 * rate. Not sooner after a picture has gone out, and never when its round is over: the app marks a buffer as in use
 * when it takes it, which is often later than that, and the next picture would be drawn into the one it reads. */
static void look_again(struct picture *p) {
  struct timespec next = {.tv_nsec = 1000000000 / p->rate - 1};
  for (uint32_t i = 0; i < p->count; i++)
    if (p->made[i].is_ours) return;
  if (p->count) pw_loop_update_timer(pw_main_loop_get_loop(p->loop), p->timer, &next, NULL, false);
}
static void on_timer(void *d, uint64_t n) {
  struct picture *p = d;
  for (uint32_t i = 0; i < p->count; i++)
    if (p->made[i].is_ours) return;
  on_process(p);
  look_again(p);
}

static void on_state(void *d, enum pw_stream_state old, enum pw_stream_state state, const char *error) {
  struct picture *p = d;
  if (state == PW_STREAM_STATE_PAUSED && !p->is_said) {
    p->is_said = 1;
    tell(p, (uint32_t[]){NODE, pw_stream_get_node_id(p->stream)}, 2);
  }
  if (state == PW_STREAM_STATE_STREAMING) {
    on_process(p);
    /* An empty round first: what goes with the first one does not always reach the app (38 of 60 starts lost it,
     * however long it was waited for), and a window at rest sends no other after it. */
    pw_stream_trigger_process(p->stream);
  }
  if (state == PW_STREAM_STATE_STREAMING || old == PW_STREAM_STATE_STREAMING)
    tell(p, (uint32_t[]){READ, state == PW_STREAM_STATE_STREAMING}, 2);
  if (state == PW_STREAM_STATE_ERROR) {
    fprintf(stderr, "picture: the stream: %s\n", error ? error : "?");
    pw_main_loop_quit(p->loop);
  }
}

static const struct pw_stream_events stream_events = {PW_VERSION_STREAM_EVENTS, .state_changed = on_state, .param_changed = on_param,
    .add_buffer = on_add, .remove_buffer = on_remove, .process = on_process};

static void ready(struct picture *p, const uint32_t *w, size_t n) {
  if (n < 3 || w[1] >= p->count || w[2] > RECTS_MAX || n < 3 + 4 * (size_t)w[2]) return;
  struct made *m = &p->made[w[1]];
  if (!m->given || !m->is_ours) return; /* the app went meanwhile */
  struct spa_buffer *b = m->given->buffer;
  struct spa_meta_header *h = spa_buffer_find_meta_data(b, SPA_META_Header, sizeof(*h));
  if (h) *h = (struct spa_meta_header){.pts = (int64_t)pw_stream_get_nsec(p->stream), .seq = p->seq++};
  struct spa_meta *damage = spa_buffer_find_meta(b, SPA_META_VideoDamage);
  if (damage) {
    struct spa_meta_region *r;
    uint32_t i = 0, n = w[2] ? w[2] : 1;
    const uint32_t all[4] = {0, 0, p->width, p->height}, *rects = w[2] ? w + 3 : all;
    spa_meta_for_each(r, damage) {
      if (i < n) r->region = SPA_REGION((int32_t)rects[4 * i], (int32_t)rects[4 * i + 1], rects[4 * i + 2], rects[4 * i + 3]);
      else r->region = SPA_REGION(0, 0, 0, 0); /* the end of the list */
      if (i++ >= n) break;
    }
  }
  for (uint32_t k = 0; k < b->n_datas; k++) b->datas[k].chunk->flags = 0;
  m->is_ours = 0;
  pw_stream_queue_buffer(p->stream, m->given);
  pw_stream_trigger_process(p->stream);
  look_again(p);
}

/* One message off the line: which one, or 0 at its end. */
static uint32_t take(struct picture *p, int flags) {
  uint32_t w[LINE_WORDS];
  union { char buf[CMSG_SPACE(sizeof(int) * BUFFERS_MADE * PLANES_MAX)]; struct cmsghdr align; } c;
  struct iovec io = {w, sizeof(w)};
  struct msghdr msg = {.msg_iov = &io, .msg_iovlen = 1, .msg_control = c.buf, .msg_controllen = sizeof(c.buf)};
  ssize_t got = recvmsg(p->line, &msg, MSG_CMSG_CLOEXEC | flags);
  if (got < 0 && errno == EAGAIN) return READY;
  if (got <= 0) { pw_main_loop_quit(p->loop); return 0; } /* the line's end: over */
  size_t n = (size_t)got / 4;
  if (w[0] == SOURCE && n >= 5 && n >= 5 + 3 * (size_t)w[4]) {
    int is_first = !p->width;
    let_go(p);
    p->width = w[1], p->height = w[2], p->rate = w[3], p->n_layouts = w[4];
    for (uint32_t i = 0; i < w[4]; i++) {
      p->layouts[i].fourcc = w[5 + 3 * i];
      p->layouts[i].modifier = w[6 + 3 * i] | (uint64_t)w[7 + 3 * i] << 32;
    }
    offer(p, is_first);
  } else if (w[0] == BUFFERS && n >= 7) {
    struct cmsghdr *h = CMSG_FIRSTHDR(&msg);
    int fds[BUFFERS_MADE * PLANES_MAX];
    uint32_t have = h && h->cmsg_type == SCM_RIGHTS ? (uint32_t)((h->cmsg_len - CMSG_LEN(0)) / sizeof(int)) : 0;
    if (have) memcpy(fds, CMSG_DATA(h), have * sizeof(int));
    let_go(p);
    p->is_card = w[1], p->fourcc = w[2], p->modifier = w[3] | (uint64_t)w[4] << 32;
    if (!w[5] || w[5] > BUFFERS_MADE || !w[6] || w[6] > PLANES_MAX || have != w[5] * w[6] || n < 7 + 2 * (size_t)have) { errno = EPROTO; die("the buffers"); }
    p->count = w[5], p->planes = w[6];
    for (uint32_t i = 0; i < have; i++) {
      struct made *m = &p->made[i / p->planes];
      if (i % p->planes == 0) *m = (struct made){.is_ours = 0};
      m->fd[i % p->planes] = fds[i];
      m->offset[i % p->planes] = w[7 + 2 * i];
      m->stride[i % p->planes] = w[8 + 2 * i];
    }
  } else if (w[0] == READY) {
    ready(p, w, n);
  }
  return w[0];
}
static void on_line(void *d, int fd, uint32_t mask) { take(d, MSG_DONTWAIT); }

int main(int argc, char **argv) {
  if (argc != 3) { fprintf(stderr, "usage: picture LINE CONNECTION (two inherited file descriptors)\n"); return 2; }
  struct picture p = {.line = atoi(argv[1])};
  pw_init(NULL, NULL);
  p.loop = pw_main_loop_new(NULL);
  struct pw_loop *l = pw_main_loop_get_loop(p.loop);
  struct pw_context *context = pw_context_new(l, pw_properties_new("module.rt", "false", NULL), 0);
  struct pw_core *core = pw_context_connect_fd(context, atoi(argv[2]), NULL, 0);
  if (!core) die("the connection");
  /* No class: a stream of the class Video/Source counts as a camera (page, section 3). */
  p.stream = pw_stream_new(core, "rouge-picture", pw_properties_new(PW_KEY_NODE_NAME, "rouge-picture", PW_KEY_MEDIA_TYPE, "Video", NULL));
  struct spa_hook hook = {0};
  pw_stream_add_listener(p.stream, &hook, &stream_events, &p);
  p.timer = pw_loop_add_timer(l, on_timer, &p);
  pw_loop_add_io(l, p.line, SPA_IO_IN | SPA_IO_HUP | SPA_IO_ERR, false, on_line, &p);
  pw_main_loop_run(p.loop);
  /* No good-bye to PipeWire: how a picture ends is not decided here. */
  _exit(0);
}
