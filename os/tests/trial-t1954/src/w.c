#include <windows.h>
#include <stdio.h>
static DWORD WINAPI th(void *p) { for (int i = 0; i < 1000; i++) InterlockedIncrement((LONG *)p); return 7; }
int main(void) {
  LONG n = 0; HANDLE h[8];
  for (int i = 0; i < 8; i++) h[i] = CreateThread(0, 0, th, &n, 0, 0);
  WaitForMultipleObjects(8, h, 1, INFINITE);
  printf("%d-bit Windows program: 8 threads counted %ld\n", (int)sizeof(void *) * 8, n);
  return n == 8000 ? 9 : 1;
}
