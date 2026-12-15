// Prints whether this process (as attributed to its responsible app, usually the terminal) is
// trusted for Accessibility. Never prompts: AXIsProcessTrusted() has no prompt option.
import ApplicationServices
print("AXIsProcessTrusted=\(AXIsProcessTrusted())")
