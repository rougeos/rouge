/* T2131, a trial that never lands: an app that is shown something, without a portal.   read NODE [choice] [slow]
 *
 * `slow`: its first picture takes it a third of a second, as with a browser that sets up its card for it.
 *
 * `choice`: it offers its layouts as the browsers do, for the other side to choose, and not as settled.
 *
 * It takes a card's buffer in the one layout that a program can read without a card's help, or else plain memory, and
 * says what it sees a quarter down the middle (a pointer may lie in the very middle):
 *   first card|plain COLOR WxH
 *   color COLOR                  each time it is another
 *   changed under me ...         a picture was drawn into while it was read (`slow`) */
#include <errno.h>
#include <linux/dma-buf.h>
#include <pipewire/pipewire.h>
#include <spa/param/buffers.h>
#include <spa/param/video/format-utils.h>
#include <spa/pod/builder.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <unistd.h>

static struct pw_stream *stream;
static struct spa_video_info_raw format;
static uint32_t color;
static int pictures, is_slow;

static void on_process(void *d) {
  struct pw_buffer *b = NULL, *next;
  while ((next = pw_stream_dequeue_buffer(stream))) {
    if (b) pw_stream_queue_buffer(stream, b);
    b = next;
  }
  if (!b) return;
  struct spa_data *s = &b->buffer->datas[0];
  int is_card = s->type == SPA_DATA_DmaBuf;
  size_t size = s->chunk->offset + (size_t)s->chunk->stride * format.size.height;
  struct dma_buf_sync sync = {DMA_BUF_SYNC_START | DMA_BUF_SYNC_READ};
  uint8_t *at = mmap(NULL, size, PROT_READ, MAP_SHARED, (int)s->fd, 0);
  if (at == MAP_FAILED) printf("cannot map a picture: %s\n", strerror(errno));
  else {
    if (is_card) ioctl((int)s->fd, DMA_BUF_IOCTL_SYNC, &sync);
    volatile uint32_t *there = (uint32_t *)(at + s->chunk->offset + (size_t)s->chunk->stride * (format.size.height / 4) + 4 * (format.size.width / 2));
    uint32_t c = *there & 0xffffff;
    if (is_slow && !pictures)
      for (int i = 0; i < 333; i++) { /* nobody may draw into it now */
        usleep(1000);
        if ((*there & 0xffffff) != c) { printf("changed under me after %d ms\n", i + 1); break; }
      }
    sync.flags = DMA_BUF_SYNC_END | DMA_BUF_SYNC_READ;
    if (is_card) ioctl((int)s->fd, DMA_BUF_IOCTL_SYNC, &sync);
    munmap(at, size);
    if (!pictures++) printf("first %s %06x %ux%u\n", is_card ? "card" : "plain", c, format.size.width, format.size.height);
    else if (c != color) printf("color %06x\n", c);
    color = c;
  }
  fflush(stdout);
  pw_stream_queue_buffer(stream, b);
}

static void on_param(void *d, uint32_t id, const struct spa_pod *param) {
  uint8_t mem[256];
  struct spa_pod_builder b = SPA_POD_BUILDER_INIT(mem, sizeof(mem));
  const struct spa_pod *params[1];
  if (id != SPA_PARAM_Format || !param || spa_format_video_raw_parse(param, &format) < 0) return;
  int is_card = spa_pod_find_prop(param, NULL, SPA_FORMAT_VIDEO_modifier) != NULL;
  params[0] = spa_pod_builder_add_object(&b, SPA_TYPE_OBJECT_ParamBuffers, SPA_PARAM_Buffers,
      SPA_PARAM_BUFFERS_dataType, SPA_POD_CHOICE_FLAGS_Int(1 << (is_card ? SPA_DATA_DmaBuf : SPA_DATA_MemFd)));
  pw_stream_update_params(stream, params, 1);
}
static void on_state(void *d, enum pw_stream_state old, enum pw_stream_state state, const char *error) {
  fprintf(stderr, "read: %s %s\n", pw_stream_state_as_string(state), error ? error : "");
}
static const struct pw_stream_events events = {PW_VERSION_STREAM_EVENTS, .state_changed = on_state, .param_changed = on_param, .process = on_process};

int main(int argc, char **argv) {
  if (argc < 2) { fprintf(stderr, "usage: read NODE [choice] [slow]\n"); return 2; }
  uint8_t mem[1024];
  struct spa_pod_builder b = SPA_POD_BUILDER_INIT(mem, sizeof(mem));
  const struct spa_pod *params[2];
  struct spa_pod_frame f, c;
  int is_choice = 0;
  for (int i = 2; i < argc; i++) is_choice |= !strcmp(argv[i], "choice"), is_slow |= !strcmp(argv[i], "slow");
  pw_init(NULL, NULL);
  struct pw_main_loop *loop = pw_main_loop_new(NULL);
  stream = pw_stream_new_simple(pw_main_loop_get_loop(loop), "shown-read", pw_properties_new(PW_KEY_MEDIA_TYPE, "Video", PW_KEY_MEDIA_CATEGORY, "Capture",
      PW_KEY_MEDIA_ROLE, "Screen", NULL), &events, NULL);
  spa_pod_builder_push_object(&b, &f, SPA_TYPE_OBJECT_Format, SPA_PARAM_EnumFormat);
  spa_pod_builder_add(&b, SPA_FORMAT_mediaType, SPA_POD_Id(SPA_MEDIA_TYPE_video), SPA_FORMAT_mediaSubtype, SPA_POD_Id(SPA_MEDIA_SUBTYPE_raw), 0);
  spa_pod_builder_prop(&b, SPA_FORMAT_VIDEO_modifier, SPA_POD_PROP_FLAG_MANDATORY | (is_choice ? SPA_POD_PROP_FLAG_DONT_FIXATE : 0));
  if (is_choice) spa_pod_builder_push_choice(&b, &c, SPA_CHOICE_Enum, 0);
  for (int i = 0; i < (is_choice ? 2 : 1); i++) spa_pod_builder_long(&b, 0); /* the one preferred, then all */
  if (is_choice) spa_pod_builder_pop(&b, &c);
  params[0] = spa_pod_builder_pop(&b, &f);
  params[1] = spa_pod_builder_add_object(&b, SPA_TYPE_OBJECT_Format, SPA_PARAM_EnumFormat,
      SPA_FORMAT_mediaType, SPA_POD_Id(SPA_MEDIA_TYPE_video), SPA_FORMAT_mediaSubtype, SPA_POD_Id(SPA_MEDIA_SUBTYPE_raw));
  if (pw_stream_connect(stream, PW_DIRECTION_INPUT, (uint32_t)atoi(argv[1]), PW_STREAM_FLAG_AUTOCONNECT, params, 2) < 0) return 1;
  pw_main_loop_run(loop);
  return 0;
}
