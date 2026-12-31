/* A 32-bit program with a window: it connects to the display, gives it a picture in shared memory and
   draws there. Linked against the 32-bit libraries that apps are given (sandbox.sh, COMPAT32). It says
   "drawn" once the picture is on the screen, and stays for SECONDS_SHOWN. */
#define _GNU_SOURCE
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/utsname.h>
#include <time.h>
#include <unistd.h>
#include <wayland-client.h>
#include "xdg-shell.h"

#define WIDTH 640
#define HEIGHT 400

static struct wl_compositor *compositor;
static struct wl_shm *shm;
static struct xdg_wm_base *base;
static int configured, drawn;

static void global(void *data, struct wl_registry *registry, uint32_t name, const char *interface, uint32_t version)
{
    if (!strcmp(interface, wl_compositor_interface.name))
        compositor = wl_registry_bind(registry, name, &wl_compositor_interface, 4);
    else if (!strcmp(interface, wl_shm_interface.name))
        shm = wl_registry_bind(registry, name, &wl_shm_interface, 1);
    else if (!strcmp(interface, xdg_wm_base_interface.name))
        base = wl_registry_bind(registry, name, &xdg_wm_base_interface, 1);
}
static void gone(void *data, struct wl_registry *registry, uint32_t name) { }
static const struct wl_registry_listener globals = { global, gone };

static void ping(void *data, struct xdg_wm_base *it, uint32_t serial) { xdg_wm_base_pong(it, serial); }
static const struct xdg_wm_base_listener pings = { ping };

static void configure(void *data, struct xdg_surface *surface, uint32_t serial)
{
    xdg_surface_ack_configure(surface, serial);
    configured = 1;
}
static const struct xdg_surface_listener surfaces = { configure };

static void shown(void *data, struct wl_callback *callback, uint32_t time) { drawn = 1; }
static const struct wl_callback_listener frames = { shown };

/* Bands of colour, and a chequered square: a picture that nothing else on a screen looks like. */
static void draw(uint32_t *pixels)
{
    static const uint32_t bands[4] = { 0xffe53935, 0xff43a047, 0xff1e88e5, 0xfffdd835 };
    for (int y = 0; y < HEIGHT; y++)
        for (int x = 0; x < WIDTH; x++)
            pixels[y * WIDTH + x] = y >= 120 && y < 280 && x >= 240 && x < 400
                ? ((x / 20 + y / 20) & 1 ? 0xffffffff : 0xff000000) : bands[x / (WIDTH / 4)];
}

int main(void)
{
    struct utsname machine;
    uname(&machine);
    printf("pointers of %zu bytes, the machine says %s\n", sizeof(void *), machine.machine);

    struct wl_display *display = wl_display_connect(NULL);
    if (!display) {
        perror("no display");
        return 1;
    }
    wl_registry_add_listener(wl_display_get_registry(display), &globals, NULL);
    wl_display_roundtrip(display);
    if (!compositor || !shm || !base) {
        puts("the display lacks what is needed");
        return 1;
    }
    xdg_wm_base_add_listener(base, &pings, NULL);
    struct wl_surface *surface = wl_compositor_create_surface(compositor);
    struct xdg_surface *window = xdg_wm_base_get_xdg_surface(base, surface);
    xdg_surface_add_listener(window, &surfaces, NULL);
    struct xdg_toplevel *top = xdg_surface_get_toplevel(window);
    xdg_toplevel_set_title(top, "A 32-bit window");
    wl_surface_commit(surface);
    while (!configured && wl_display_dispatch(display) >= 0) ;

    size_t size = WIDTH * HEIGHT * 4;
    int file = memfd_create("window", MFD_CLOEXEC);
    if (file < 0 || ftruncate(file, size)) {
        perror("no shared memory");
        return 1;
    }
    uint32_t *pixels = mmap(NULL, size, PROT_READ | PROT_WRITE, MAP_SHARED, file, 0);
    if (pixels == MAP_FAILED) {
        perror("no mapping");
        return 1;
    }
    draw(pixels);
    struct wl_shm_pool *pool = wl_shm_create_pool(shm, file, size);
    struct wl_buffer *buffer = wl_shm_pool_create_buffer(pool, 0, WIDTH, HEIGHT, WIDTH * 4, WL_SHM_FORMAT_XRGB8888);
    wl_callback_add_listener(wl_surface_frame(surface), &frames, NULL);
    wl_surface_attach(surface, buffer, 0, 0);
    wl_surface_damage_buffer(surface, 0, 0, WIDTH, HEIGHT);
    wl_surface_commit(surface);
    while (!drawn && wl_display_dispatch(display) >= 0) ;
    if (!drawn) {
        puts("the display went away");
        return 1;
    }
    puts("drawn");
    fflush(stdout);
    const char *seconds = getenv("SECONDS_SHOWN");
    time_t end = time(NULL) + (seconds ? atoi(seconds) : 1);
    while (time(NULL) < end && wl_display_roundtrip(display) >= 0)
        usleep(100000);
    return 0;
}
