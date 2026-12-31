/* The kernel's headers leave this one to the C library. */
struct sockaddr {
    unsigned short sa_family;
    char sa_data[14];
};
