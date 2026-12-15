// The VoiceOver path, from inside the app: an inserted library that walks this process's own
// accessibility tree through the public AX API (AXUIElementCreateApplication(getpid())), from a
// background thread, so every request goes through the accessibility server that answers
// VoiceOver and Voice Control, and the app's main thread answers it as it would answer them.
// The in-process walker (axdump) calls the NSAccessibility methods directly instead, which can
// differ from what the server hands out. Same line format as the Rune job's axdump-external.swift.
//
// Needs the calling app (the terminal that started the app) to be trusted for Accessibility
// already; it never prompts. When the app's window list is empty (a window on a Space that is not
// active is not listed), the walk starts at the focused element's window instead.
//
//   AXSRV_OUT=<file> AXSRV_DELAY=<s> [AXSRV_TAB=<id> AXSRV_STEPS="tab-tasks tab-text ..."]
// Build: clang -dynamiclib -fobjc-arc -framework AppKit -framework ApplicationServices -o libaxserver.dylib axserver.m
#import <AppKit/AppKit.h>
#import <ApplicationServices/ApplicationServices.h>

static id attr(AXUIElementRef e, NSString *name) {
    CFTypeRef v = NULL;
    if (AXUIElementCopyAttributeValue(e, (__bridge CFStringRef)name, &v) != kAXErrorSuccess || !v) return nil;
    return CFBridgingRelease(v);
}
static NSArray *names(AXUIElementRef e) {
    CFArrayRef v = NULL;
    return AXUIElementCopyAttributeNames(e, &v) == kAXErrorSuccess ? CFBridgingRelease(v) : @[];
}
static NSArray *pnames(AXUIElementRef e) {
    CFArrayRef v = NULL;
    return AXUIElementCopyParameterizedAttributeNames(e, &v) == kAXErrorSuccess ? CFBridgingRelease(v) : @[];
}
static NSArray *actions(AXUIElementRef e) {
    CFArrayRef v = NULL;
    return AXUIElementCopyActionNames(e, &v) == kAXErrorSuccess ? CFBridgingRelease(v) : @[];
}
static BOOL settable(AXUIElementRef e, NSString *n) {
    Boolean b = false;
    return AXUIElementIsAttributeSettable(e, (__bridge CFStringRef)n, &b) == kAXErrorSuccess && b;
}
static NSString *desc(id v) {
    if (!v) return @"";
    if ([v isKindOfClass:[NSString class]]) { NSString *s = v; return s.length > 60 ? [[s substringToIndex:60] stringByAppendingString:@"…"] : s; }
    if ([v isKindOfClass:[NSNumber class]]) return [v stringValue];
    if ([v isKindOfClass:[NSAttributedString class]]) return [NSString stringWithFormat:@"attributed(%@)", [[v string] substringToIndex:MIN((NSUInteger)40, [[v string] length])]];
    if ([v isKindOfClass:[NSArray class]]) return [NSString stringWithFormat:@"array(%lu)", (unsigned long)[v count]];
    if (CFGetTypeID((__bridge CFTypeRef)v) == AXValueGetTypeID()) {
        AXValueRef ax = (__bridge AXValueRef)v; CGRect r; CGPoint p; CGSize s; CFRange g;
        switch (AXValueGetType(ax)) {
            case kAXValueTypeCGRect: AXValueGetValue(ax, kAXValueTypeCGRect, &r); return [NSString stringWithFormat:@"rect(%d,%d,%d,%d)", (int)r.origin.x, (int)r.origin.y, (int)r.size.width, (int)r.size.height];
            case kAXValueTypeCGPoint: AXValueGetValue(ax, kAXValueTypeCGPoint, &p); return [NSString stringWithFormat:@"point(%d,%d)", (int)p.x, (int)p.y];
            case kAXValueTypeCGSize: AXValueGetValue(ax, kAXValueTypeCGSize, &s); return [NSString stringWithFormat:@"size(%d,%d)", (int)s.width, (int)s.height];
            case kAXValueTypeCFRange: AXValueGetValue(ax, kAXValueTypeCFRange, &g); return [NSString stringWithFormat:@"range(%ld,%ld)", (long)g.location, (long)g.length];
            default: return @"axvalue";
        }
    }
    if (CFGetTypeID((__bridge CFTypeRef)v) == AXUIElementGetTypeID()) return @"element";
    return NSStringFromClass([v class]);
}
static NSString *strip(NSArray *a) {
    NSMutableArray *o = [NSMutableArray array];
    for (NSString *s in a) [o addObject:[s hasPrefix:@"AX"] ? [s substringFromIndex:2] : s];
    return [o componentsJoinedByString:@","];
}

static void walk(AXUIElementRef e, int depth, NSMutableString *out, int *count) {
    if (depth > 50 || *count > 5000) return;
    (*count)++;
    NSString *role = attr(e, @"AXRole") ?: @"?";
    if ([role isEqualToString:@"AXMenuBar"]) return;
    NSMutableString *line = [NSMutableString stringWithString:[@"" stringByPaddingToLength:depth * 2 withString:@" " startingAtIndex:0]];
    [line appendString:role];
    NSString *sub = attr(e, @"AXSubrole");
    if ([sub isKindOfClass:[NSString class]] && sub.length) [line appendFormat:@"/%@", sub];
    for (NSArray *kv in @[@[@"AXIdentifier", @"id"], @[@"AXTitle", @"title"], @[@"AXDescription", @"desc"], @[@"AXValue", @"value"]]) {
        NSString *s = desc(attr(e, kv[0]));
        if (s.length) [line appendFormat:@" %@=\"%@\"", kv[1], [s stringByReplacingOccurrencesOfString:@"\n" withString:@"\\n"]];
    }
    NSArray *acts = actions(e);
    if (acts.count) [line appendFormat:@" actions=[%@]", strip(acts)];
    NSMutableArray *set = [NSMutableArray array];
    for (NSString *n in names(e)) if (settable(e, n)) [set addObject:n];
    if (set.count) [line appendFormat:@" settable=[%@]", strip(set)];
    NSArray *params = pnames(e);
    if (params.count) [line appendFormat:@" params=%lu", (unsigned long)params.count];
    if ([role isEqualToString:@"AXTextField"] || [role isEqualToString:@"AXTextArea"]) {
        NSMutableArray *samples = [NSMutableArray array];
        CFRange r = CFRangeMake(0, 3);
        AXValueRef rv = AXValueCreate(kAXValueTypeCFRange, &r);
        for (NSString *p in @[@"AXStringForRange", @"AXBoundsForRange"]) {
            if (![params containsObject:p]) continue;
            CFTypeRef o = NULL;
            AXError err = AXUIElementCopyParameterizedAttributeValue(e, (__bridge CFStringRef)p, rv, &o);
            [samples addObject:[NSString stringWithFormat:@"%@=%@", [p substringFromIndex:2], err == kAXErrorSuccess ? desc(CFBridgingRelease(o)) : [NSString stringWithFormat:@"error %d", (int)err]]];
        }
        CFRelease(rv);
        if (samples.count) [line appendFormat:@" samples=[%@]", [samples componentsJoinedByString:@"; "]];
    }
    [line appendFormat:@" frame=%@", desc(attr(e, @"AXFrame"))];
    [out appendFormat:@"%@\n", line];
    NSArray *kids = attr(e, @"AXChildren");
    NSUInteger i = 0;
    for (id k in kids) {
        if (i++ >= 120) { [out appendFormat:@"%@… %lu more children\n", [@"" stringByPaddingToLength:(depth + 1) * 2 withString:@" " startingAtIndex:0], (unsigned long)(kids.count - 120)]; break; }
        walk((__bridge AXUIElementRef)k, depth + 1, out, count);
    }
}

static AXUIElementRef windowOf(AXUIElementRef e) {
    for (int i = 0; i < 80 && e; i++) {
        NSString *role = attr(e, @"AXRole");
        if ([role isEqualToString:@"AXWindow"]) return e;
        id p = attr(e, @"AXParent");
        e = p ? (__bridge AXUIElementRef)p : NULL;
        if (p) CFRetain(e);  // kept alive for the rest of the walk
    }
    return NULL;
}

static void dumpTo(NSString *path, NSString *label) {
    AXUIElementRef app = AXUIElementCreateApplication(getpid());
    AXUIElementSetMessagingTimeout(app, 5);
    NSMutableString *out = [NSMutableString string];
    [out appendFormat:@"# %@ — through the accessibility server (AXUIElementCreateApplication of this process), trusted=%d\n", label, AXIsProcessTrusted()];
    NSArray *wins = attr(app, @"AXWindows") ?: @[];
    [out appendFormat:@"# AXWindows: %lu\n", (unsigned long)wins.count];
    NSMutableArray *roots = [NSMutableArray arrayWithArray:wins];
    if (!roots.count) {
        id f = attr(app, @"AXFocusedUIElement");
        [out appendFormat:@"# AXFocusedUIElement: %@\n", f ? attr((__bridge AXUIElementRef)f, @"AXRole") : @"none"];
        AXUIElementRef w = f ? windowOf((__bridge AXUIElementRef)f) : NULL;
        if (w) [roots addObject:(__bridge id)w];
        id mw = attr(app, @"AXMainWindow");
        if (!w && mw) [roots addObject:mw];
    }
    int count = 0;
    NSDate *t0 = [NSDate date];
    for (id w in roots) walk((__bridge AXUIElementRef)w, 0, out, &count);
    [out appendFormat:@"# %d elements in %.0f ms\n", count, -[t0 timeIntervalSinceNow] * 1000];
    [out writeToFile:path atomically:YES encoding:NSUTF8StringEncoding error:nil];
    CFRelease(app);
}

__attribute__((constructor)) static void start(void) {
    const char *outp = getenv("AXSRV_OUT");
    if (!outp) return;
    NSString *base = [NSString stringWithUTF8String:outp];
    double delay = getenv("AXSRV_DELAY") ? atof(getenv("AXSRV_DELAY")) : 4.0;
    NSString *label = getenv("AXSRV_LABEL") ? [NSString stringWithUTF8String:getenv("AXSRV_LABEL")] : @"screen";
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(delay * NSEC_PER_SEC)), dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
        dumpTo(base, label);
        if (getenv("AXSRV_QUIT")) dispatch_async(dispatch_get_main_queue(), ^{ exit(0); });
    });
}
