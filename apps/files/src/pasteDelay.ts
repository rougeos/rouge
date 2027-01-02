// The one switch between the two ways a paste is shown (T3072), for the owner to choose:
//   0    the transfer window comes at once, as approved (D550);
//   500  it comes once a paste has lasted half a second. A quicker one shows no window, takes no
//        keyboard, and leaves the new items selected in the list. Whatever asks, fails or is not
//        whole brings the window however quick it was. A window without the keyboard is T3100.
export const PASTE_WINDOW_DELAY: number = 0;
