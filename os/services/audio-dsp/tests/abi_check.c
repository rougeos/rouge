/* SPDX-License-Identifier: GPL-3.0-only */
/* Compile-time Linux LP64 ALSA Control + PCM UAPI ABI verification (src/alsa.rs, src/alsa_linux.rs, src/pcm_linux.rs). */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <signal.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <sound/asound.h>
#include <sound/tlv.h>
#include <sys/eventfd.h>
#include <sys/ioctl.h>
#include <time.h>

#define CHECK(expr) _Static_assert((expr), "ABI mismatch: " #expr)

/* Control struct sizes and key offsets (src/alsa.rs) */
CHECK(sizeof(struct snd_ctl_card_info) == 376);
CHECK(offsetof(struct snd_ctl_card_info, card) == 0);
CHECK(offsetof(struct snd_ctl_card_info, id) == 8);

CHECK(sizeof(struct snd_ctl_elem_id) == 64);
CHECK(offsetof(struct snd_ctl_elem_id, numid) == 0);
CHECK(offsetof(struct snd_ctl_elem_id, iface) == 4);
CHECK(offsetof(struct snd_ctl_elem_id, device) == 8);
CHECK(offsetof(struct snd_ctl_elem_id, subdevice) == 12);
CHECK(offsetof(struct snd_ctl_elem_id, name) == 16);
CHECK(offsetof(struct snd_ctl_elem_id, index) == 60);

CHECK(sizeof(struct snd_ctl_event) == 72);
CHECK(offsetof(struct snd_ctl_event, type) == 0);
CHECK(offsetof(struct snd_ctl_event, data.elem.mask) == 4);
CHECK(offsetof(struct snd_ctl_event, data.elem.id) == 8);

CHECK(sizeof(struct snd_ctl_elem_list) == 80);
CHECK(offsetof(struct snd_ctl_elem_list, offset) == 0);
CHECK(offsetof(struct snd_ctl_elem_list, space) == 4);
CHECK(offsetof(struct snd_ctl_elem_list, used) == 8);
CHECK(offsetof(struct snd_ctl_elem_list, count) == 12);
CHECK(offsetof(struct snd_ctl_elem_list, pids) == 16);
CHECK(offsetof(struct snd_ctl_elem_list, reserved) == 24);

CHECK(sizeof(struct snd_ctl_elem_info) == 272);
CHECK(offsetof(struct snd_ctl_elem_info, id) == 0);
CHECK(offsetof(struct snd_ctl_elem_info, type) == 64);
CHECK(offsetof(struct snd_ctl_elem_info, access) == 68);
CHECK(offsetof(struct snd_ctl_elem_info, count) == 72);
CHECK(offsetof(struct snd_ctl_elem_info, owner) == 76);
CHECK(offsetof(struct snd_ctl_elem_info, value.integer.min) == 80);
CHECK(offsetof(struct snd_ctl_elem_info, value.integer.max) == 88);
CHECK(offsetof(struct snd_ctl_elem_info, value.integer.step) == 96);
CHECK(offsetof(struct snd_ctl_elem_info, value.integer64.min) == 80);
CHECK(offsetof(struct snd_ctl_elem_info, value.integer64.max) == 88);
CHECK(offsetof(struct snd_ctl_elem_info, value.integer64.step) == 96);
CHECK(offsetof(struct snd_ctl_elem_info, value.enumerated.items) == 80);
CHECK(offsetof(struct snd_ctl_elem_info, value.enumerated.item) == 84);
CHECK(offsetof(struct snd_ctl_elem_info, value.enumerated.name) == 88);
CHECK(offsetof(struct snd_ctl_elem_info, value.enumerated.names_ptr) == 152);
CHECK(offsetof(struct snd_ctl_elem_info, value.enumerated.names_length) == 160);
CHECK(offsetof(struct snd_ctl_elem_info, reserved) == 208);

CHECK(sizeof(struct snd_ctl_elem_value) == 1224);
CHECK(offsetof(struct snd_ctl_elem_value, id) == 0);
CHECK(offsetof(struct snd_ctl_elem_value, value.integer.value) == 72);
CHECK(offsetof(struct snd_ctl_elem_value, value.integer64.value) == 72);
CHECK(offsetof(struct snd_ctl_elem_value, value.enumerated.item) == 72);
CHECK(offsetof(struct snd_ctl_elem_value, reserved) == 1096);

CHECK(sizeof(struct snd_ctl_tlv) == 8);
CHECK(offsetof(struct snd_ctl_tlv, numid) == 0);
CHECK(offsetof(struct snd_ctl_tlv, length) == 4);
CHECK(offsetof(struct snd_ctl_tlv, tlv) == 8);

/* ALSA control ioctl numbers */
CHECK((uint32_t)SNDRV_CTL_IOCTL_CARD_INFO == 0x81785501U);
CHECK((uint32_t)SNDRV_CTL_IOCTL_ELEM_LIST == 0xC0505510U);
CHECK((uint32_t)SNDRV_CTL_IOCTL_ELEM_INFO == 0xC1105511U);
CHECK((uint32_t)SNDRV_CTL_IOCTL_ELEM_READ == 0xC4C85512U);
CHECK((uint32_t)SNDRV_CTL_IOCTL_ELEM_WRITE == 0xC4C85513U);
CHECK((uint32_t)SNDRV_CTL_IOCTL_ELEM_LOCK == 0x40405514U);
CHECK((uint32_t)SNDRV_CTL_IOCTL_ELEM_UNLOCK == 0x40405515U);
CHECK((uint32_t)SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS == 0xC0045516U);
CHECK((uint32_t)SNDRV_CTL_IOCTL_TLV_READ == 0xC008551AU);

/* ALSA control element types, ifaces, access, TLV, and event masks */
CHECK(SNDRV_CTL_ELEM_TYPE_BOOLEAN == 1);
CHECK(SNDRV_CTL_ELEM_TYPE_INTEGER == 2);
CHECK(SNDRV_CTL_ELEM_TYPE_ENUMERATED == 3);
CHECK(SNDRV_CTL_ELEM_TYPE_INTEGER64 == 6);
CHECK(SNDRV_CTL_ELEM_IFACE_MIXER == 2);
CHECK(SNDRV_CTL_ELEM_IFACE_PCM == 3);
CHECK(SNDRV_CTL_ELEM_ACCESS_TLV_READ == (1U << 4));
CHECK(SNDRV_CTL_TLVT_CONTAINER == 0U);
CHECK(SNDRV_CTL_TLVT_DB_SCALE == 1U);
CHECK(SNDRV_CTL_TLVD_DB_SCALE_MASK == 0xffffU);
CHECK(SNDRV_CTL_TLVD_DB_SCALE_MUTE == 0x10000U);
CHECK(SNDRV_CTL_EVENT_ELEM == 0);
CHECK(SNDRV_CTL_EVENT_MASK_VALUE == (1U << 0));
CHECK(SNDRV_CTL_EVENT_MASK_INFO == (1U << 1));
CHECK(SNDRV_CTL_EVENT_MASK_TLV == (1U << 3));
CHECK((uint32_t)SNDRV_CTL_EVENT_MASK_REMOVE == 0xffffffffU);

/* ALSA PCM struct sizes, key offsets, constants, and ioctls (src/alsa.rs, src/pcm_linux.rs) */
CHECK(SNDRV_PCM_STREAM_PLAYBACK == 0);
CHECK(SNDRV_PCM_STREAM_CAPTURE == 1);
CHECK(SNDRV_PCM_STATE_OPEN == 0);
CHECK(SNDRV_PCM_STATE_SETUP == 1);
CHECK(SNDRV_PCM_STATE_PREPARED == 2);
CHECK(SNDRV_PCM_STATE_RUNNING == 3);
CHECK(SNDRV_PCM_STATE_XRUN == 4);
CHECK(SNDRV_PCM_STATE_DRAINING == 5);
CHECK(SNDRV_PCM_STATE_PAUSED == 6);
CHECK(SNDRV_PCM_STATE_SUSPENDED == 7);
CHECK(SNDRV_PCM_STATE_DISCONNECTED == 8);

CHECK(SNDRV_PCM_ACCESS_RW_INTERLEAVED == 3);
CHECK(SNDRV_PCM_FORMAT_S16_LE == 2);
CHECK(SNDRV_PCM_FORMAT_S32_LE == 10);
CHECK(SNDRV_PCM_SUBFORMAT_STD == 0);
CHECK(SNDRV_PCM_HW_PARAM_ACCESS == 0);
CHECK(SNDRV_PCM_HW_PARAM_FORMAT == 1);
CHECK(SNDRV_PCM_HW_PARAM_SUBFORMAT == 2);
CHECK(SNDRV_PCM_HW_PARAM_FIRST_INTERVAL == 8);
CHECK(SNDRV_PCM_HW_PARAM_CHANNELS == 10);
CHECK(SNDRV_PCM_HW_PARAM_RATE == 11);
CHECK(SNDRV_PCM_HW_PARAM_PERIOD_SIZE == 13);
CHECK(SNDRV_PCM_HW_PARAM_BUFFER_SIZE == 17);
CHECK(SNDRV_PCM_HW_PARAMS_NORESAMPLE == (1U << 0));

CHECK(sizeof(struct snd_pcm_info) == 288);
CHECK(offsetof(struct snd_pcm_info, device) == 0);
CHECK(offsetof(struct snd_pcm_info, subdevice) == 4);
CHECK(offsetof(struct snd_pcm_info, stream) == 8);
CHECK(offsetof(struct snd_pcm_info, card) == 12);
CHECK(offsetof(struct snd_pcm_info, id) == 16);
CHECK(offsetof(struct snd_pcm_info, name) == 80);

CHECK(sizeof(struct snd_pcm_status) == 152);
CHECK(offsetof(struct snd_pcm_status, state) == 0);
CHECK(offsetof(struct snd_pcm_status, delay) == 56);
CHECK(offsetof(struct snd_pcm_status, avail) == 64);

CHECK(sizeof(struct snd_mask) == 32);
CHECK(sizeof(struct snd_interval) == 12);
CHECK(offsetof(struct snd_interval, min) == 0);
CHECK(offsetof(struct snd_interval, max) == 4);

CHECK(sizeof(struct snd_pcm_hw_params) == 608);
CHECK(offsetof(struct snd_pcm_hw_params, flags) == 0);
CHECK(offsetof(struct snd_pcm_hw_params, masks) == 4);
CHECK(offsetof(struct snd_pcm_hw_params, mres) == 100);
CHECK(offsetof(struct snd_pcm_hw_params, intervals) == 260);
CHECK(offsetof(struct snd_pcm_hw_params, ires) == 404);
CHECK(offsetof(struct snd_pcm_hw_params, rmask) == 512);
CHECK(offsetof(struct snd_pcm_hw_params, cmask) == 516);
CHECK(offsetof(struct snd_pcm_hw_params, info) == 520);
CHECK(offsetof(struct snd_pcm_hw_params, msbits) == 524);
CHECK(offsetof(struct snd_pcm_hw_params, rate_num) == 528);
CHECK(offsetof(struct snd_pcm_hw_params, rate_den) == 532);
CHECK(offsetof(struct snd_pcm_hw_params, fifo_size) == 536);
CHECK(offsetof(struct snd_pcm_hw_params, sync) == 544);
CHECK(offsetof(struct snd_pcm_hw_params, reserved) == 560);

CHECK(sizeof(struct snd_pcm_sw_params) == 136);
CHECK(offsetof(struct snd_pcm_sw_params, tstamp_mode) == 0);
CHECK(offsetof(struct snd_pcm_sw_params, period_step) == 4);
CHECK(offsetof(struct snd_pcm_sw_params, sleep_min) == 8);
CHECK(offsetof(struct snd_pcm_sw_params, avail_min) == 16);
CHECK(offsetof(struct snd_pcm_sw_params, xfer_align) == 24);
CHECK(offsetof(struct snd_pcm_sw_params, start_threshold) == 32);
CHECK(offsetof(struct snd_pcm_sw_params, stop_threshold) == 40);
CHECK(offsetof(struct snd_pcm_sw_params, silence_threshold) == 48);
CHECK(offsetof(struct snd_pcm_sw_params, silence_size) == 56);
CHECK(offsetof(struct snd_pcm_sw_params, boundary) == 64);
CHECK(offsetof(struct snd_pcm_sw_params, proto) == 72);
CHECK(offsetof(struct snd_pcm_sw_params, tstamp_type) == 76);
CHECK(offsetof(struct snd_pcm_sw_params, reserved) == 80);

CHECK(sizeof(struct snd_xferi) == 24);
CHECK(offsetof(struct snd_xferi, result) == 0);
CHECK(offsetof(struct snd_xferi, buf) == 8);
CHECK(offsetof(struct snd_xferi, frames) == 16);

CHECK((uint32_t)SNDRV_PCM_IOCTL_INFO == 0x81204101U);
CHECK((uint32_t)SNDRV_PCM_IOCTL_HW_REFINE == 0xC2604110U);
CHECK((uint32_t)SNDRV_PCM_IOCTL_HW_PARAMS == 0xC2604111U);
CHECK((uint32_t)SNDRV_PCM_IOCTL_SW_PARAMS == 0xC0884113U);
CHECK((uint32_t)SNDRV_PCM_IOCTL_STATUS == 0x80984120U);
CHECK((uint32_t)SNDRV_PCM_IOCTL_DELAY == 0x80084121U);
CHECK((uint32_t)SNDRV_PCM_IOCTL_PREPARE == 0x00004140U);
CHECK((uint32_t)SNDRV_PCM_IOCTL_START == 0x00004142U);
CHECK((uint32_t)SNDRV_PCM_IOCTL_DROP == 0x00004143U);
CHECK((uint32_t)SNDRV_PCM_IOCTL_WRITEI_FRAMES == 0x40184150U);
CHECK((uint32_t)SNDRV_PCM_IOCTL_READI_FRAMES == 0x80184151U);

/* POSIX/Linux clocks, signals, errnos, poll, open flags, and structs (src/alsa_linux.rs) */
CHECK(CLOCK_MONOTONIC == 1);
CHECK(CLOCK_BOOTTIME == 7);
CHECK(SIGINT == 2);
CHECK(SIGTERM == 15);
CHECK(EINTR == 4);
CHECK(EAGAIN == 11);
CHECK(EBUSY == 16);
CHECK(ENODEV == 19);
CHECK(EINVAL == 22);
CHECK(EPIPE == 32);
CHECK(ESTRPIPE == 86);
CHECK(ETIMEDOUT == 110);
CHECK(POLLIN == 0x0001);
CHECK(POLLOUT == 0x0004);
CHECK(POLLERR == 0x0008);
CHECK(POLLHUP == 0x0010);
CHECK(POLLNVAL == 0x0020);
CHECK(O_NONBLOCK == 04000);
CHECK(O_CLOEXEC == 02000000);
CHECK(EFD_NONBLOCK == 04000);
CHECK(EFD_CLOEXEC == 02000000);
#if defined(__x86_64__)
CHECK(O_NOFOLLOW == 0400000);
#elif defined(__aarch64__)
CHECK(O_NOFOLLOW == 0100000);
#else
#error "unsupported architecture for rouge-audio-dsp ABI check"
#endif

CHECK(sizeof(struct pollfd) == 8);
CHECK(offsetof(struct pollfd, fd) == 0);
CHECK(offsetof(struct pollfd, events) == 4);
CHECK(offsetof(struct pollfd, revents) == 6);

CHECK(sizeof(struct timespec) == 16);
CHECK(offsetof(struct timespec, tv_sec) == 0);
CHECK(offsetof(struct timespec, tv_nsec) == 8);

CHECK(sizeof(sigset_t) == 128);
CHECK(sizeof(struct sigaction) == 152);
CHECK(offsetof(struct sigaction, sa_handler) == 0);
CHECK(offsetof(struct sigaction, sa_mask) == 8);
CHECK(offsetof(struct sigaction, sa_flags) == 136);
CHECK(offsetof(struct sigaction, sa_restorer) == 144);

int main(void) {
    /* Verify little-endian bitfield position of snd_interval.integer == (1 << 2). */
    struct snd_interval iv = {0};
    iv.integer = 1;
    uint32_t raw_flags = 0;
    __builtin_memcpy(&raw_flags, ((const char *)&iv) + 8, sizeof(raw_flags));
    if (raw_flags != (1U << 2)) {
        fprintf(stderr, "snd_interval.integer bitfield mismatch: 0x%x\n", raw_flags);
        return 1;
    }
    puts("audio-dsp C header ABI check passed (control + PCM)");
    return 0;
}
