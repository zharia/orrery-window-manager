#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>
#include <wayland-client.h>
#include "xdg-shell-client-protocol.h"

struct state {
    struct wl_compositor *compositor;
    struct wl_shm *shm;
    struct wl_seat *seat;
    struct wl_keyboard *keyboard;
    struct xdg_wm_base *wm_base;
    uint32_t seat_capabilities;
    int seat_capabilities_seen;
    int keyboard_keymap_seen;
    int keyboard_enter_seen;
    int keyboard_leave_seen;
    int keyboard_key_pressed_seen;
    int keyboard_key_released_seen;
    struct wl_surface *surface;
    struct xdg_surface *xdg_surface;
    struct xdg_toplevel *toplevel;
    int configured;
    int popup_configured;
    int popup_closed;
    struct wl_surface *popup_surface;
    struct xdg_surface *popup_xdg_surface;
    struct xdg_positioner *popup_positioner;
    struct xdg_popup *popup;
    int closed;
};

static void wm_ping(void *data, struct xdg_wm_base *wm, uint32_t serial) {
    (void)data;
    xdg_wm_base_pong(wm, serial);
}
static const struct xdg_wm_base_listener wm_listener = { .ping = wm_ping };

static void xdg_configure(void *data, struct xdg_surface *surface, uint32_t serial) {
    struct state *s = data;
    xdg_surface_ack_configure(surface, serial);
    if (surface == s->popup_xdg_surface) s->popup_configured = 1;
    else s->configured = 1;
}
static const struct xdg_surface_listener xdg_surface_events = {
    .configure = xdg_configure,
};

static void toplevel_configure(void *data, struct xdg_toplevel *toplevel,
                               int32_t width, int32_t height, struct wl_array *states) {
    (void)data; (void)toplevel; (void)width; (void)height; (void)states;
}
static void toplevel_close(void *data, struct xdg_toplevel *toplevel) {
    (void)toplevel;
    ((struct state *)data)->closed = 1;
}
static void toplevel_configure_bounds(void *data, struct xdg_toplevel *toplevel,
                                      int32_t width, int32_t height) {
    (void)data; (void)toplevel; (void)width; (void)height;
}
static void toplevel_wm_capabilities(void *data, struct xdg_toplevel *toplevel,
                                     struct wl_array *capabilities) {
    (void)data; (void)toplevel; (void)capabilities;
}
static void popup_configure(void *data, struct xdg_popup *popup,
                            int32_t x, int32_t y, int32_t width, int32_t height) {
    (void)data; (void)popup; (void)x; (void)y; (void)width; (void)height;
}
static void popup_done(void *data, struct xdg_popup *popup) {
    (void)popup;
    ((struct state *)data)->popup_closed = 1;
}
static void popup_repositioned(void *data, struct xdg_popup *popup, uint32_t token) {
    (void)data; (void)popup; (void)token;
}
static const struct xdg_popup_listener popup_events = {
    .configure = popup_configure,
    .popup_done = popup_done,
    .repositioned = popup_repositioned,
};

static const struct xdg_toplevel_listener toplevel_events = {
    .configure = toplevel_configure,
    .close = toplevel_close,
    .configure_bounds = toplevel_configure_bounds,
    .wm_capabilities = toplevel_wm_capabilities,
};

static void seat_capabilities(void *data, struct wl_seat *seat, uint32_t capabilities) {
    (void)seat;
    struct state *s = data;
    s->seat_capabilities = capabilities;
    s->seat_capabilities_seen = 1;
}
static void keyboard_keymap(void *data, struct wl_keyboard *keyboard,
                            uint32_t format, int32_t fd, uint32_t size) {
    (void)keyboard; (void)format; (void)size;
    close(fd);
    ((struct state *)data)->keyboard_keymap_seen = 1;
}
static void keyboard_enter(void *data, struct wl_keyboard *keyboard, uint32_t serial,
                           struct wl_surface *surface, struct wl_array *keys) {
    (void)keyboard; (void)serial; (void)keys;
    struct state *s = data;
    if (surface == s->surface) s->keyboard_enter_seen = 1;
}
static void keyboard_leave(void *data, struct wl_keyboard *keyboard, uint32_t serial,
                           struct wl_surface *surface) {
    (void)keyboard; (void)serial;
    struct state *s = data;
    if (surface == s->surface) s->keyboard_leave_seen = 1;
}
static void keyboard_key(void *data, struct wl_keyboard *keyboard, uint32_t serial,
                         uint32_t time, uint32_t key, uint32_t state) {
    (void)keyboard; (void)serial; (void)time; (void)key;
    struct state *s = data;
    if (state == WL_KEYBOARD_KEY_STATE_PRESSED) s->keyboard_key_pressed_seen++;
    if (state == WL_KEYBOARD_KEY_STATE_RELEASED) s->keyboard_key_released_seen++;
}
static void keyboard_modifiers(void *data, struct wl_keyboard *keyboard, uint32_t serial,
                               uint32_t depressed, uint32_t latched,
                               uint32_t locked, uint32_t group) {
    (void)data; (void)keyboard; (void)serial;
    (void)depressed; (void)latched; (void)locked; (void)group;
}
static void keyboard_repeat_info(void *data, struct wl_keyboard *keyboard,
                                 int32_t rate, int32_t delay) {
    (void)data; (void)keyboard; (void)rate; (void)delay;
}
static const struct wl_keyboard_listener keyboard_events = {
    .keymap = keyboard_keymap,
    .enter = keyboard_enter,
    .leave = keyboard_leave,
    .key = keyboard_key,
    .modifiers = keyboard_modifiers,
    .repeat_info = keyboard_repeat_info,
};

static void seat_name(void *data, struct wl_seat *seat, const char *name) {
    (void)data; (void)seat; (void)name;
}
static const struct wl_seat_listener seat_events = {
    .capabilities = seat_capabilities,
    .name = seat_name,
};

static void global(void *data, struct wl_registry *registry, uint32_t name,
                   const char *interface, uint32_t version) {
    struct state *s = data;
    if (!strcmp(interface, wl_compositor_interface.name))
        s->compositor = wl_registry_bind(registry, name, &wl_compositor_interface,
                                         version < 4 ? version : 4);
    else if (!strcmp(interface, wl_shm_interface.name))
        s->shm = wl_registry_bind(registry, name, &wl_shm_interface, 1);
    else if (!strcmp(interface, wl_seat_interface.name))
        s->seat = wl_registry_bind(registry, name, &wl_seat_interface, 1);
    else if (!strcmp(interface, xdg_wm_base_interface.name))
        s->wm_base = wl_registry_bind(registry, name, &xdg_wm_base_interface,
                                      version < 5 ? version : 5);
}
static void global_remove(void *data, struct wl_registry *registry, uint32_t name) {
    (void)data; (void)registry; (void)name;
}
static const struct wl_registry_listener registry_events = {
    .global = global,
    .global_remove = global_remove,
};

static int shm_file(size_t length) {
    char path[] = "/tmp/orrery-shm-XXXXXX";
    int fd = mkstemp(path);
    if (fd < 0) return -1;
    unlink(path);
    if (ftruncate(fd, (off_t)length) < 0) {
        close(fd);
        return -1;
    }
    return fd;
}

int main(void) {
    struct state s = {0};
    struct wl_display *display = wl_display_connect(NULL);
    if (!display) {
        fprintf(stderr, "wl_display_connect: %s\n", strerror(errno));
        return 1;
    }
    struct wl_registry *registry = wl_display_get_registry(display);
    wl_registry_add_listener(registry, &registry_events, &s);
    if (wl_display_roundtrip(display) < 0 ||
        !s.compositor || !s.shm || !s.seat || !s.wm_base) {
        fprintf(stderr, "required compositor, SHM, seat or XDG global missing\n");
        goto fail;
    }
    wl_seat_add_listener(s.seat, &seat_events, &s);
    const uint32_t expected_seat_capabilities =
        WL_SEAT_CAPABILITY_KEYBOARD | WL_SEAT_CAPABILITY_POINTER;
    if (wl_display_roundtrip(display) < 0 || !s.seat_capabilities_seen ||
        s.seat_capabilities != expected_seat_capabilities) {
        fprintf(stderr,
                "seat must advertise keyboard and pointer capabilities before client input\n");
        goto fail;
    }
    s.keyboard = wl_seat_get_keyboard(s.seat);
    if (!s.keyboard) {
        fprintf(stderr, "wl_seat.get_keyboard did not create a keyboard resource\n");
        goto fail;
    }
    wl_keyboard_add_listener(s.keyboard, &keyboard_events, &s);
    if (wl_display_roundtrip(display) < 0 || !s.keyboard_keymap_seen) {
        fprintf(stderr, "wl_keyboard keymap was not delivered to the client\n");
        goto fail;
    }
    xdg_wm_base_add_listener(s.wm_base, &wm_listener, &s);

    s.surface = wl_compositor_create_surface(s.compositor);
    s.xdg_surface = xdg_wm_base_get_xdg_surface(s.wm_base, s.surface);
    xdg_surface_add_listener(s.xdg_surface, &xdg_surface_events, &s);
    s.toplevel = xdg_surface_get_toplevel(s.xdg_surface);
    xdg_toplevel_add_listener(s.toplevel, &toplevel_events, &s);
    wl_surface_commit(s.surface);
    if (wl_display_roundtrip(display) < 0 || !s.configured) {
        fprintf(stderr, "initial xdg_surface configure was not received\n");
        goto fail;
    }

    const int32_t width = 64, height = 64, stride = width * 4;
    const size_t length = (size_t)stride * (size_t)height;
    int fd = shm_file(length);
    if (fd < 0) goto fail;
    void *mapping = mmap(NULL, length, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
    if (mapping == MAP_FAILED) { close(fd); goto fail; }
    memset(mapping, 0x55, length);
    struct wl_shm_pool *pool = wl_shm_create_pool(s.shm, fd, (int32_t)length);
    struct wl_buffer *buffer = wl_shm_pool_create_buffer(
        pool, 0, width, height, stride, WL_SHM_FORMAT_XRGB8888);
    wl_shm_pool_destroy(pool);
    munmap(mapping, length);
    close(fd);
    if (!buffer) goto fail;

    wl_surface_attach(s.surface, buffer, 0, 0);
    wl_surface_damage(s.surface, 0, 0, width, height);
    wl_surface_commit(s.surface);

    const int passive_client = getenv("ORRERY_SMOKE_PASSIVE_CLIENT") != NULL;
    if (!passive_client) {
        // Exercise the real xdg_popup configure/ack/buffer lifecycle. A grab is
        // intentionally omitted: this test isolates mapping and presentation
        // from input-serial validation.
        if (wl_display_roundtrip(display) < 0) {
            fprintf(stderr, "parent toplevel did not complete its first commit\\n");
            goto fail;
        }
        s.popup_surface = wl_compositor_create_surface(s.compositor);
        s.popup_xdg_surface = xdg_wm_base_get_xdg_surface(s.wm_base, s.popup_surface);
        xdg_surface_add_listener(s.popup_xdg_surface, &xdg_surface_events, &s);
        s.popup_positioner = xdg_wm_base_create_positioner(s.wm_base);
        xdg_positioner_set_size(s.popup_positioner, 32, 32);
        xdg_positioner_set_anchor_rect(s.popup_positioner, 8, 8, 1, 1);
        xdg_positioner_set_anchor(s.popup_positioner, XDG_POSITIONER_ANCHOR_TOP_LEFT);
        xdg_positioner_set_gravity(s.popup_positioner, XDG_POSITIONER_GRAVITY_BOTTOM_RIGHT);
        xdg_positioner_set_constraint_adjustment(s.popup_positioner,
            XDG_POSITIONER_CONSTRAINT_ADJUSTMENT_SLIDE_X |
            XDG_POSITIONER_CONSTRAINT_ADJUSTMENT_SLIDE_Y);
        s.popup = xdg_surface_get_popup(s.popup_xdg_surface, s.xdg_surface, s.popup_positioner);
        if (!s.popup) {
            fprintf(stderr, "xdg_surface.get_popup failed\\n");
            goto fail;
        }
        xdg_popup_add_listener(s.popup, &popup_events, &s);
        wl_surface_commit(s.popup_surface);
        int popup_configure_roundtrips = 0;
        while (!s.popup_configured && popup_configure_roundtrips < 20) {
            if (wl_display_roundtrip(display) < 0) {
                fprintf(stderr, "Wayland roundtrip failed while waiting for popup configure\\n");
                goto fail;
            }
            popup_configure_roundtrips++;
        }
        if (!s.popup_configured) {
            fprintf(stderr, "xdg_popup did not receive xdg_surface.configure\\n");
            goto fail;
        }
        const int32_t popup_width = 32, popup_height = 32, popup_stride = popup_width * 4;
        const size_t popup_length = (size_t)popup_stride * (size_t)popup_height;
        int popup_fd = shm_file(popup_length);
        if (popup_fd < 0) goto fail;
        void *popup_mapping = mmap(NULL, popup_length, PROT_READ | PROT_WRITE, MAP_SHARED, popup_fd, 0);
        if (popup_mapping == MAP_FAILED) { close(popup_fd); goto fail; }
        memset(popup_mapping, 0x22, popup_length);
        struct wl_shm_pool *popup_pool = wl_shm_create_pool(s.shm, popup_fd, (int32_t)popup_length);
        struct wl_buffer *popup_buffer = wl_shm_pool_create_buffer(
            popup_pool, 0, popup_width, popup_height, popup_stride, WL_SHM_FORMAT_XRGB8888);
        wl_shm_pool_destroy(popup_pool);
        munmap(popup_mapping, popup_length);
        close(popup_fd);
        if (!popup_buffer) goto fail;
        wl_surface_attach(s.popup_surface, popup_buffer, 0, 0);
        wl_surface_damage(s.popup_surface, 0, 0, popup_width, popup_height);
        wl_surface_commit(s.popup_surface);
        if (wl_display_roundtrip(display) < 0) {
            fprintf(stderr, "popup buffer commit roundtrip failed\\n");
            goto fail;
        }
        wl_buffer_destroy(popup_buffer);
        puts("Wayland xdg_popup lifecycle passed: parent, positioner, popup configure/ack, SHM attach and commit");
    }

    if (passive_client) {
        // Keep a second independent Wayland connection mapped while the
        // primary client exercises focus and keyboard delivery.
        for (int i = 0; i < 100; i++) {
            usleep(16000);
            if (wl_display_roundtrip(display) < 0) {
                fprintf(stderr, "Wayland roundtrip failed while holding second client mapped\\n");
                goto fail;
            }
        }
    } else {
        // Mapping deliberately starts a 220 ms compositor-owned fade. Wait
        // until the entering surface becomes focusable before checking input.
        int enter_roundtrips = 0;
        while (!s.keyboard_enter_seen && !s.closed && enter_roundtrips < 40) {
            usleep(16000);
            if (wl_display_roundtrip(display) < 0) {
                fprintf(stderr, "Wayland roundtrip failed while waiting for keyboard.enter\\n");
                goto fail;
            }
            enter_roundtrips++;
        }
        if (s.closed || !s.keyboard_enter_seen) {
            fprintf(stderr,
                    "SHM commit failed or wl_keyboard.enter was not delivered after window fade-in\\n");
            goto fail;
        }

        // The smoke server injects a test-only key sequence after mapping.
        int key_roundtrips = 0;
        while ((!s.keyboard_key_pressed_seen || !s.keyboard_key_released_seen) &&
               key_roundtrips < 10) {
            if (wl_display_roundtrip(display) < 0) {
                fprintf(stderr, "Wayland roundtrip failed while waiting for keyboard keys\\n");
                goto fail;
            }
            key_roundtrips++;
        }
        if (!s.keyboard_key_pressed_seen || !s.keyboard_key_released_seen) {
            fprintf(stderr, "focused client did not receive wl_keyboard.key press and release\\n");
            goto fail;
        }
    }

    // Destroy the popup role and its xdg_surface before the parent
    // xdg_wm_base. xdg-shell requires child roles to be destroyed first.
    if (!passive_client && s.popup) {
        wl_surface_attach(s.popup_surface, NULL, 0, 0);
        wl_surface_commit(s.popup_surface);
        if (wl_display_roundtrip(display) < 0) goto fail;
        xdg_popup_destroy(s.popup);
        xdg_surface_destroy(s.popup_xdg_surface);
        wl_surface_destroy(s.popup_surface);
        xdg_positioner_destroy(s.popup_positioner);
        s.popup = NULL;
        s.popup_xdg_surface = NULL;
        s.popup_surface = NULL;
        s.popup_positioner = NULL;
    }

    // Explicitly detach the committed buffer so the compositor must observe
    // the mapped -> unmapped scene transition before destruction.
    wl_surface_attach(s.surface, NULL, 0, 0);
    wl_surface_commit(s.surface);
    if (wl_display_roundtrip(display) < 0 ||
        (!passive_client && !s.keyboard_leave_seen)) {
        fprintf(stderr,
                "SHM detach failed or wl_keyboard.leave was not delivered for the unmapped surface\\n");
        goto fail;
    }

    wl_buffer_destroy(buffer);
    xdg_toplevel_destroy(s.toplevel);
    xdg_surface_destroy(s.xdg_surface);
    wl_surface_destroy(s.surface);
    xdg_wm_base_destroy(s.wm_base);
    wl_keyboard_destroy(s.keyboard);
    wl_seat_destroy(s.seat);
    wl_shm_destroy(s.shm);
    wl_compositor_destroy(s.compositor);
    wl_registry_destroy(registry);
    if (wl_display_roundtrip(display) < 0) goto fail;
    wl_display_disconnect(display);
    puts(passive_client
        ? "Second Wayland client passed: independent connection, XDG configure, SHM map/unmap, teardown"
        : "Wayland client lifecycle passed: globals, seat capabilities, wl_keyboard keymap/enter/key/leave, XDG configure/ack, SHM attach/detach, teardown");
    return 0;

fail:
    wl_display_disconnect(display);
    return 1;
}
