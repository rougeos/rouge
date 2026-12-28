/* The kernel clears all of the last page of a program's data, not only what the file asks for: the C
   library's loader takes its first memory from there. This program is so small that its file goes on in
   that page, so it does without show.h, which would take more room. */
#include <stdint.h>
#include <stdio.h>

extern char _edata, _end;

int main(void)
{
    uintptr_t file_ends = (uintptr_t)&_edata, end = (uintptr_t)&_end, page_ends = (end + 4095) & ~4095u;
    int left = 0;
    for (const char *at = &_end; (uintptr_t)at < page_ends; at++) left += *at != 0;
    printf("the file ends in the last page: %s\n", (file_ends & ~4095u) == (end & ~4095u) ? "yes" : "NO");
    printf("room behind the end: %s\n", page_ends - end > 64 ? "yes" : "NO");
    printf("bytes that are not zero there: %d\n", left);
    return 0;
}
