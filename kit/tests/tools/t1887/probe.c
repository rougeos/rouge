/* T1887, a trial: does this Vulkan loader keep a refusing driver open when the switch is set as it
 * is loaded and taken out again? The arguments: "switch" to set it. */
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(int argc, char **argv) {
  int with = argc > 1 && !strcmp(argv[1], "switch");
  if (with) setenv("VK_LOADER_DISABLE_DYNAMIC_LIBRARY_UNLOADING", "1", 1);
  void *vk = dlopen("libvulkan.so.1", RTLD_LAZY | RTLD_LOCAL | RTLD_NODELETE);
  if (with) unsetenv("VK_LOADER_DISABLE_DYNAMIC_LIBRARY_UNLOADING");
  if (!vk) { printf("probe: no loader: %s\n", dlerror()); return 1; }
  int (*ask)(const char *, unsigned *, void *) = dlsym(vk, "vkEnumerateInstanceExtensionProperties");
  unsigned n = 0;
  for (int i = 0; i < 3; i++) ask(0, &n, 0);
  fprintf(stderr, "probe: asked three times\n");
  _Exit(0);
}
