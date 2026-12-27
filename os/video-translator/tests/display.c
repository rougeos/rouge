/* For tests/virtual-decoder only: a screen that libva takes.
 *
 * libva finds the graphics card of an X screen through DRI3, which the test's virtual screen does
 * not have. Loaded before the player, this answers with the card's own file instead. */
#include <fcntl.h>
#include <stdlib.h>
#include <va/va_drm.h>

VADisplay vaGetDisplay(void *screen)
{
    (void)screen;
    return vaGetDisplayDRM(open(getenv("TEST_CARD"), O_RDWR | O_CLOEXEC));
}
