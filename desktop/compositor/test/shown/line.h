/* T2131, a trial that never lands. The line between the compositor and the picture process: one inherited pair of
 * sockets (SOCK_SEQPACKET), one packet a message, 32-bit words in the machine's own order. The end of the line is
 * the end of the picture: there is no message for it. The same words are in src/shown.rs.
 *
 * To the picture process:
 *   SOURCE   width, height, pictures a second at most, n, n * (fourcc, modifier low, modifier high)
 *            What can be drawn, and into which layouts. n = 0: plain memory alone.
 *   BUFFERS  is_card, fourcc, modifier low, high, count, planes, count * planes * (offset, stride)
 *            with count * planes file descriptors. The compositor made them and draws into them.
 *   READY    buffer, n, n * (x, y, width, height): finished, and what changed since the last one (n = 0: all).
 * From it:
 *   NODE     the stream's number
 *   LAYOUT   fourcc, n, n * (modifier low, high): what the app can read too. n = 0: plain memory.
 *   FREE     buffer: the compositor may draw into it
 *   READ     is_read: whether an app is reading */
#include <stdint.h>
enum { SOURCE = 1, BUFFERS = 2, READY = 3, NODE = 11, LAYOUT = 12, FREE = 13, READ = 14 };
#define LINE_WORDS 1024
#define BUFFERS_MADE 3
#define PLANES_MAX 4
#define RECTS_MAX 16
