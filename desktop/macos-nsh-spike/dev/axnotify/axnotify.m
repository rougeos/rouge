// Logs every accessibility notification this process posts through AppKit's public functions,
// so value-change, focus-change and selection-change notifications can be observed in-process
// without any system permission. Loaded only into our own demo with DYLD_INSERT_LIBRARIES; it
// interposes NSAccessibilityPostNotification and NSAccessibilityPostNotificationWithUserInfo.
//
// Limit: calls AppKit makes to itself inside AppKit (for example from NSTextField internals) are
// not routed through the interposed symbol, so only notifications posted from outside AppKit
// (Rune's AccessKit adapter, our own code) are guaranteed to be seen.
//
// Build: clang -dynamiclib -fobjc-arc -framework AppKit -o libaxnotify.dylib axnotify.m

#import <AppKit/AppKit.h>
#include <stdio.h>

static FILE *out(void) {
    static FILE *f;
    if (!f) {
        const char *p = getenv("AXNOTIFY_LOG");
        f = p ? fopen(p, "a") : stderr;
        if (!f) f = stderr;
    }
    return f;
}

static void log_note(id element, NSString *name, NSDictionary *info) {
    NSString *role = @"?", *ident = @"", *title = @"";
    @try {
        if ([element respondsToSelector:@selector(accessibilityAttributeValue:)]) {
            id r = [element accessibilityAttributeValue:NSAccessibilityRoleAttribute];
            if ([r isKindOfClass:[NSString class]]) role = r;
            id i = [element accessibilityAttributeValue:NSAccessibilityIdentifierAttribute];
            if ([i isKindOfClass:[NSString class]]) ident = i;
            id t = [element accessibilityAttributeValue:NSAccessibilityDescriptionAttribute];
            if (![t isKindOfClass:[NSString class]] || [t length] == 0) t = [element accessibilityAttributeValue:NSAccessibilityTitleAttribute];
            if ([t isKindOfClass:[NSString class]]) title = t;
        }
    } @catch (NSException *e) {}
    fprintf(out(), "{\"t\":%.6f,\"note\":\"%s\",\"role\":\"%s\",\"id\":\"%s\",\"label\":\"%s\",\"class\":\"%s\",\"info\":%d}\n",
            [[NSProcessInfo processInfo] systemUptime], [name UTF8String], [role UTF8String], [ident UTF8String],
            [[title stringByReplacingOccurrencesOfString:@"\"" withString:@"'"] UTF8String],
            object_getClassName(element), info ? (int)[info count] : -1);
    fflush(out());
}

static void my_post(id element, NSAccessibilityNotificationName name) {
    log_note(element, name, nil);
    NSAccessibilityPostNotification(element, name);
}

static void my_post_info(id element, NSAccessibilityNotificationName name, NSDictionary *info) {
    log_note(element, name, info);
    NSAccessibilityPostNotificationWithUserInfo(element, name, info);
}

__attribute__((used)) static struct { const void *replacement; const void *original; } interposers[]
    __attribute__((section("__DATA,__interpose"))) = {
    { (const void *)my_post, (const void *)NSAccessibilityPostNotification },
    { (const void *)my_post_info, (const void *)NSAccessibilityPostNotificationWithUserInfo },
};
