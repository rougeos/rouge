/* The one header that a compiler brings, for tests that use none but the kernel's. */
#define offsetof(type, field) __builtin_offsetof(type, field)
typedef __SIZE_TYPE__ size_t;
