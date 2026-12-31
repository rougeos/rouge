// TEST IMAGE AND CHECKS ONLY (task T2477): a made-up sound card, for what the session manager does with
// outputs (os/tests/sound-choice-guest.py). It has sockets of a kind, each with what is known of it, and no
// sound: the outputs that use them are made by the check. A line "INDEX yes|no|unknown" on standard input
// changes what is known of one, as plugging in does; the end of the input ends the card. A screen's socket can
// tell the screen's own name, as the kernel does for a connected one.
//     card NAME INDEX:TYPE:AVAILABLE:PRIORITY:DESCRIPTION[|SCREEN]...     prints its number in the sound server
#include <pipewire/pipewire.h>
#include <spa/monitor/device.h>
#include <spa/monitor/utils.h>
#include <spa/param/param.h>
#include <spa/param/route.h>
#include <spa/param/audio/format-utils.h>
#include <spa/pod/builder.h>
#include <spa/pod/filter.h>
#include <spa/utils/result.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
struct port { int index, priority; char type[32], available[16], description[64], screen[64]; };
static struct port ports[16]; static int n_ports;
static struct pw_main_loop *loop; static struct spa_hook_list hooks; static struct spa_param_info params[2];
static struct spa_dict_item items[4]; static struct spa_dict props;
static void info(uint64_t mask) {
  struct spa_device_info i = SPA_DEVICE_INFO_INIT(); i.change_mask = mask; i.props = &props; i.params = params; i.n_params = 2;
  spa_device_emit_info(&hooks, &i);
}
static int add_listener(void *o, struct spa_hook *l, const struct spa_device_events *e, void *d) {
  struct spa_hook_list save; spa_hook_list_isolate(&hooks, &save, l, e, d);
  info(SPA_DEVICE_CHANGE_MASK_PROPS | SPA_DEVICE_CHANGE_MASK_PARAMS); spa_hook_list_join(&hooks, &save); return 0;
}
static int do_sync(void *o, int seq) { spa_device_emit_result(&hooks, seq, 0, 0, NULL); return 0; }
static int enum_params(void *o, int seq, uint32_t id, uint32_t start, uint32_t num, const struct spa_pod *filter) {
  if (id != SPA_PARAM_EnumRoute && id != SPA_PARAM_Route) return -ENOENT;
  for (uint32_t i = start, n = 0; i < (uint32_t)n_ports && n < num; i++, n++) {
    struct port *p = &ports[i]; uint8_t buf[1024]; struct spa_pod_builder b = SPA_POD_BUILDER_INIT(buf, sizeof(buf)); struct spa_pod_frame f[2];
    uint32_t a = !strcmp(p->available, "yes") ? SPA_PARAM_AVAILABILITY_yes : !strcmp(p->available, "no") ? SPA_PARAM_AVAILABILITY_no : SPA_PARAM_AVAILABILITY_unknown;
    spa_pod_builder_push_object(&b, &f[0], SPA_TYPE_OBJECT_ParamRoute, id);
    spa_pod_builder_add(&b, SPA_PARAM_ROUTE_index, SPA_POD_Int(p->index), SPA_PARAM_ROUTE_direction, SPA_POD_Id(SPA_DIRECTION_OUTPUT),
      SPA_PARAM_ROUTE_name, SPA_POD_String(p->type), SPA_PARAM_ROUTE_description, SPA_POD_String(p->description),
      SPA_PARAM_ROUTE_priority, SPA_POD_Int(p->priority), SPA_PARAM_ROUTE_available, SPA_POD_Id(a), 0);
    spa_pod_builder_prop(&b, SPA_PARAM_ROUTE_info, 0); spa_pod_builder_push_struct(&b, &f[1]);
    spa_pod_builder_int(&b, p->screen[0] ? 2 : 1); spa_pod_builder_string(&b, "port.type"); spa_pod_builder_string(&b, p->type);
    if (p->screen[0]) { spa_pod_builder_string(&b, "device.product.name"); spa_pod_builder_string(&b, p->screen); }
    spa_pod_builder_pop(&b, &f[1]);
    spa_pod_builder_add(&b, SPA_PARAM_ROUTE_devices, SPA_POD_Array(sizeof(int32_t), SPA_TYPE_Int, 1, &p->index), 0);
    if (id == SPA_PARAM_Route) spa_pod_builder_add(&b, SPA_PARAM_ROUTE_device, SPA_POD_Int(p->index), 0);
    struct spa_result_device_params r = { .id = id, .index = i, .next = i + 1, .param = spa_pod_builder_pop(&b, &f[0]) };
    spa_device_emit_result(&hooks, seq, 0, SPA_RESULT_TYPE_DEVICE_PARAMS, &r);
  }
  return 0;
}
static int set_param(void *o, uint32_t id, uint32_t flags, const struct spa_pod *p) { return 0; }
static const struct spa_device_methods methods = { SPA_VERSION_DEVICE_METHODS, .add_listener = add_listener, .sync = do_sync, .enum_params = enum_params, .set_param = set_param };
static void line(void *d, int fd, uint32_t mask) {
  char s[256]; ssize_t n = read(fd, s, sizeof(s) - 1); if (n <= 0) { pw_main_loop_quit(loop); return; } s[n] = 0;
  int i; char a[16]; if (sscanf(s, "%d %15s", &i, a) != 2) return;
  for (int k = 0; k < n_ports; k++) if (ports[k].index == i) strcpy(ports[k].available, a);
  for (int k = 0; k < 2; k++) params[k].flags ^= SPA_PARAM_INFO_SERIAL;
  info(SPA_DEVICE_CHANGE_MASK_PARAMS);
}
static void bound(void *d, uint32_t id) { printf("%u\n", id); fflush(stdout); }
static const struct pw_proxy_events proxy_events = { PW_VERSION_PROXY_EVENTS, .bound = bound };
int main(int c, char **v) {
  if (c < 3) { fprintf(stderr, "card NAME INDEX:TYPE:AVAILABLE:PRIORITY:DESCRIPTION...\n"); return 2; }
  pw_init(&c, &v);
  for (int i = 2; i < c && n_ports < 16; i++) { struct port *p = &ports[n_ports++];
    if (sscanf(v[i], "%d:%31[^:]:%15[^:]:%d:%63[^|\n]|%63[^\n]", &p->index, p->type, p->available, &p->priority, p->description, p->screen) < 5) { fprintf(stderr, "not a socket: %s\n", v[i]); return 2; } }
  params[0] = SPA_PARAM_INFO(SPA_PARAM_EnumRoute, SPA_PARAM_INFO_READ); params[1] = SPA_PARAM_INFO(SPA_PARAM_Route, SPA_PARAM_INFO_READWRITE);
  items[0] = SPA_DICT_ITEM_INIT("device.name", v[1]); items[1] = SPA_DICT_ITEM_INIT("media.class", "Audio/Device");
  items[2] = SPA_DICT_ITEM_INIT("device.description", "Some Chipset Audio Engine"); items[3] = SPA_DICT_ITEM_INIT("device.bus", "pci"); props = SPA_DICT_INIT(items, 4);
  spa_hook_list_init(&hooks);
  struct spa_device dev; dev.iface = SPA_INTERFACE_INIT(SPA_TYPE_INTERFACE_Device, SPA_VERSION_DEVICE, &methods, NULL);
  loop = pw_main_loop_new(NULL); struct pw_context *x = pw_context_new(pw_main_loop_get_loop(loop), NULL, 0); struct pw_core *core = pw_context_connect(x, NULL, 0);
  if (!core) { perror("connect"); return 1; }
  struct pw_proxy *proxy = pw_core_export(core, SPA_TYPE_INTERFACE_Device, &props, &dev, 0); struct spa_hook h; spa_zero(h);
  if (!proxy) { perror("export"); return 1; }
  pw_proxy_add_listener(proxy, &h, &proxy_events, NULL);
  pw_loop_add_io(pw_main_loop_get_loop(loop), 0, SPA_IO_IN | SPA_IO_HUP, false, line, NULL);
  pw_main_loop_run(loop); return 0;
}
