// In-process accessibility dump for a process we do not build (node or bun running the React
// demo): loaded with DYLD_INSERT_LIBRARIES, it waits AXDUMP_DELAY seconds, then walks the app's
// windows through the NSAccessibility protocol on the main thread (as VoiceOver's requests are
// answered) and writes one line per element to AXDUMP_OUT. Windows only, never the menu bar.
#import <AppKit/AppKit.h>
#import <objc/message.h>

static NSString *str(id v) {
    if (!v) return nil;
    if ([v isKindOfClass:[NSString class]]) return v;
    if ([v isKindOfClass:[NSAttributedString class]]) return [v string];
    if ([v isKindOfClass:[NSNumber class]]) return [v stringValue];
    return [v description];
}

static id get(id e, NSString *attr) {
    @try {
        if ([e respondsToSelector:@selector(accessibilityAttributeValue:)]) {
            id v = [e accessibilityAttributeValue:attr];
            if (v) return v;
        }
    } @catch (NSException *x) {}
    return nil;
}

static NSArray *kids(id e) {
    id v = get(e, NSAccessibilityChildrenAttribute);
    if ([v isKindOfClass:[NSArray class]] && [v count]) return v;
    @try { if ([e respondsToSelector:@selector(accessibilityChildren)]) return [e accessibilityChildren] ?: @[]; } @catch (NSException *x) {}
    return @[];
}

static BOOL ignored(id e) {
    @try { if ([e respondsToSelector:@selector(isAccessibilityElement)] && [e isKindOfClass:[NSAccessibilityElement class]]) return ![e isAccessibilityElement]; } @catch (NSException *x) {}
    @try { if ([e respondsToSelector:@selector(accessibilityIsIgnored)]) return [e accessibilityIsIgnored]; } @catch (NSException *x) {}
    return NO;
}

static NSString *mget(id e, SEL s) {
    @try {
        if ([e respondsToSelector:s] && (![e respondsToSelector:@selector(isAccessibilitySelectorAllowed:)] || [e isAccessibilitySelectorAllowed:s])) {
            id v = ((id (*)(id, SEL))objc_msgSend)(e, s);
            return str(v);
        }
    } @catch (NSException *x) {}
    return nil;
}

static void walk(id e, int depth, NSMutableString *out, int *count) {
    if (depth > 40 || *count > 4000) return;
    if (ignored(e)) { for (id k in kids(e)) walk(k, depth, out, count); return; }
    (*count)++;
    NSString *role = str(get(e, NSAccessibilityRoleAttribute)) ?: mget(e, @selector(accessibilityRole));
    NSString *sub = str(get(e, NSAccessibilitySubroleAttribute)) ?: mget(e, @selector(accessibilitySubrole));
    NSString *ident = str(get(e, NSAccessibilityIdentifierAttribute)) ?: mget(e, @selector(accessibilityIdentifier));
    NSString *title = str(get(e, NSAccessibilityTitleAttribute)) ?: mget(e, @selector(accessibilityTitle));
    NSString *label = str(get(e, NSAccessibilityDescriptionAttribute)) ?: mget(e, @selector(accessibilityLabel));
    NSString *value = str(get(e, NSAccessibilityValueAttribute)) ?: mget(e, @selector(accessibilityValue));
    NSMutableArray *acts = [NSMutableArray array];
    @try { if ([e respondsToSelector:@selector(accessibilityActionNames)]) [acts addObjectsFromArray:[e accessibilityActionNames] ?: @[]]; } @catch (NSException *x) {}
    if ([e isKindOfClass:[NSAccessibilityElement class]]) {
        if ([e isAccessibilitySelectorAllowed:@selector(accessibilityPerformPress)]) [acts addObject:@"Press"];
        if ([e isAccessibilitySelectorAllowed:@selector(accessibilityPerformIncrement)]) [acts addObject:@"Increment"];
    }
    NSMutableString *line = [NSMutableString stringWithString:[@"" stringByPaddingToLength:depth * 2 withString:@" " startingAtIndex:0]];
    [line appendString:role ?: @"?"];
    if (sub.length) [line appendFormat:@"/%@", sub];
    if (ident.length) [line appendFormat:@" id=\"%@\"", ident];
    if (title.length) [line appendFormat:@" title=\"%@\"", title];
    if (label.length) [line appendFormat:@" desc=\"%@\"", label];
    if (value.length) [line appendFormat:@" value=\"%@\"", value.length > 50 ? [[value substringToIndex:50] stringByAppendingString:@"…"] : value];
    if (acts.count) [line appendFormat:@" actions=[%@]", [acts componentsJoinedByString:@","]];
    [line appendFormat:@"  <%@>\n", NSStringFromClass([e class])];
    [out appendString:line];
    for (id k in kids(e)) walk(k, depth + 1, out, count);
}

__attribute__((constructor)) static void start(void) {
    const char *outp = getenv("AXDUMP_OUT");
    if (!outp) return;
    NSString *path = [NSString stringWithUTF8String:outp];
    double delay = getenv("AXDUMP_DELAY") ? atof(getenv("AXDUMP_DELAY")) : 4.0;
    // First pass at `delay` walks the tree as it is; AXDUMP_MANUAL=1 also sets AXManualAccessibility
    // on the app first (what Voice Control and other assistive apps do), 0.5 s before the walk.
    BOOL manual = getenv("AXDUMP_MANUAL") && atoi(getenv("AXDUMP_MANUAL")) == 1;
    if (manual) {
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)((delay - 0.5) * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{
            @try { [NSApp accessibilitySetValue:@YES forAttribute:@"AXManualAccessibility"]; } @catch (NSException *x) {}
        });
    }
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(delay * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{
        NSMutableString *out = [NSMutableString string];
        if (manual) [out appendString:@"# AXManualAccessibility set on the app 0.5 s before this walk\n"];
        int count = 0;
        NSDate *t0 = [NSDate date];
        for (NSWindow *w in [NSApp windows]) {
            if (!w.isVisible) continue;
            walk(w, 0, out, &count);
        }
        [out appendFormat:@"# %d elements in %.1f ms\n", count, -[t0 timeIntervalSinceNow] * 1000];
        [out writeToFile:path atomically:YES encoding:NSUTF8StringEncoding error:nil];
    });
}
