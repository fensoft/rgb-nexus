// Cocoa integration only. Slint/winit owns the application delegate and event loop.
#import <AppKit/AppKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#include <fcntl.h>
#include <sys/file.h>
#include <unistd.h>

static NSString *const showNotification = @"info.fensoft.rgbhub.studio.show";
typedef void (*PowerCallback)(bool);

@interface StudioMenu : NSObject
@property(nonatomic, strong) NSStatusItem *item;
@property(nonatomic, strong) NSMutableArray<NSNumber *> *pending;
@property(nonatomic) PowerCallback power;
@property(nonatomic) BOOL tray;
@end

@implementation StudioMenu
- (instancetype)init {
    if ((self = [super init])) _pending = [NSMutableArray array];
    return self;
}

- (void)enqueue:(int)action {
    [_pending addObject:@(action)];
}

- (int)dequeue {
    if (!_pending.count) return 0;
    int action = _pending.firstObject.intValue;
    [_pending removeObjectAtIndex:0];
    return action;
}

- (void)selected:(NSMenuItem *)sender {
    [self enqueue:(int)sender.tag];
}

- (void)show:(NSNotification *)note {
    [self enqueue:1];
}

// Finder reuses the already running bundle instead of spawning a second process.
- (void)reopen:(NSAppleEventDescriptor *)event reply:(NSAppleEventDescriptor *)reply {
    [self enqueue:1];
}

- (void)didLaunch:(NSNotification *)note {
    [NSAppleEventManager.sharedAppleEventManager setEventHandler:self andSelector:@selector(reopen:reply:)
                                                  forEventClass:kCoreEventClass andEventID:kAEReopenApplication];
    if (_tray) [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
}

- (void)powerChanged:(NSNotification *)note {
    _power([note.name isEqualToString:NSWorkspaceWillSleepNotification]);
}

- (void)installMenu {
    _item = [NSStatusBar.systemStatusBar statusItemWithLength:NSVariableStatusItemLength];
    _item.button.image = [NSImage imageWithSystemSymbolName:@"lightbulb.fill"
                                 accessibilityDescription:@"RGB Nexus"];
    if (!_item.button.image) _item.button.title = @"RGB";
    _item.button.toolTip = @"RGB Nexus";
    NSMenu *menu = [[NSMenu alloc] initWithTitle:@"RGB Nexus"];
    for (NSInteger i = 0; i < 4; ++i) {
        if (i == 1 || i == 3) [menu addItem:NSMenuItem.separatorItem];
        NSMenuItem *item = [menu addItemWithTitle:@""
                                          action:@selector(selected:)
                                   keyEquivalent:i == 3 ? @"q" : @""];
        item.target = self;
        item.tag = i + 1;
    }
    _item.menu = menu;
}
@end

static StudioMenu *menu;
static int lockFile = -1;

bool studio_install(bool tray, PowerCallback power) {
    @autoreleasepool {
        if (menu) return true;
        if ([NSRunningApplication runningApplicationsWithBundleIdentifier:@"info.fensoft.rgbhub"].count) {
            if (!tray) {
                NSAlert *alert = [[NSAlert alloc] init];
                alert.messageText = @"RGB Nexus is already running";
                alert.informativeText = @"Quit the original RGB Nexus before starting Studio so only one app controls your lights.";
                [alert runModal];
            }
            return false;
        }
        NSDistributedNotificationCenter *distributed = NSDistributedNotificationCenter.defaultCenter;
        NSString *path = [NSTemporaryDirectory() stringByAppendingPathComponent:@"info.fensoft.rgbhub.studio.lock"];
        lockFile = open(path.fileSystemRepresentation, O_RDWR | O_CREAT | O_CLOEXEC | O_NOFOLLOW, 0600);
        if (lockFile < 0 || flock(lockFile, LOCK_EX | LOCK_NB) != 0) {
            if (lockFile >= 0 && errno == EWOULDBLOCK) {
                if (!tray) [distributed postNotificationName:showNotification object:nil
                                                    userInfo:nil deliverImmediately:YES];
            } else {
                NSLog(@"RGB Nexus: cannot lock %@: %s", path, strerror(errno));
            }
            if (lockFile >= 0) close(lockFile);
            lockFile = -1;
            return false;
        }
        menu = [StudioMenu new];
        menu.power = power;
        menu.tray = tray;
        [distributed addObserver:menu selector:@selector(show:) name:showNotification object:nil];
        NSNotificationCenter *workspace = NSWorkspace.sharedWorkspace.notificationCenter;
        [workspace addObserver:menu selector:@selector(powerChanged:) name:NSWorkspaceWillSleepNotification object:nil];
        [workspace addObserver:menu selector:@selector(powerChanged:) name:NSWorkspaceDidWakeNotification object:nil];
        [NSApplication sharedApplication];
        [menu installMenu];
        [NSNotificationCenter.defaultCenter addObserver:menu selector:@selector(didLaunch:)
                                                  name:NSApplicationDidFinishLaunchingNotification object:nil];
        if (tray) [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        return true;
    }
}

void studio_set_title(int action, const char *title) {
    @autoreleasepool {
        [menu.item.menu itemWithTag:action].title = [NSString stringWithUTF8String:title];
    }
}

int studio_poll(void) {
    return [menu dequeue];
}

void studio_hide(void) {
    @autoreleasepool {
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
    }
}

void studio_focus(void) {
    @autoreleasepool {
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        [NSApp unhide:nil];
        if ([NSApp respondsToSelector:@selector(activate)]) [NSApp performSelector:@selector(activate)];
        else [NSApp activateIgnoringOtherApps:YES];
        for (NSWindow *window in NSApp.windows) {
            if (!window.canBecomeMainWindow) continue;
            if (window.miniaturized) [window deminiaturize:nil];
            [window makeKeyAndOrderFront:nil];
            break;
        }
    }
}

void studio_cleanup(void) {
    @autoreleasepool {
        if (!menu) return;
        [NSAppleEventManager.sharedAppleEventManager removeEventHandlerForEventClass:kCoreEventClass
                                                                        andEventID:kAEReopenApplication];
        [NSNotificationCenter.defaultCenter removeObserver:menu];
        [NSDistributedNotificationCenter.defaultCenter removeObserver:menu];
        [NSWorkspace.sharedWorkspace.notificationCenter removeObserver:menu];
        [NSStatusBar.systemStatusBar removeStatusItem:menu.item];
        menu = nil;
        close(lockFile);
        lockFile = -1;
    }
}

void studio_open_url(const char *text) {
    @autoreleasepool {
        NSURL *url = [NSURL URLWithString:[NSString stringWithUTF8String:text]];
        if ([url.scheme.lowercaseString isEqualToString:@"https"])
            [NSWorkspace.sharedWorkspace openURL:url];
    }
}

int studio_choose_backup(bool save, char **path) {
    @autoreleasepool {
        NSSavePanel *panel = save ? NSSavePanel.savePanel : NSOpenPanel.openPanel;
        panel.allowedContentTypes = @[UTTypeJSON];
        if (save) panel.nameFieldStringValue = @"RGB Nexus.json";
        if ([panel runModal] != NSModalResponseOK) return 0;
        const char *selected = panel.URL.fileSystemRepresentation;
        *path = selected ? strdup(selected) : NULL;
        return *path ? 1 : -1;
    }
}

void studio_free_path(char *path) {
    free(path);
}

// Read only the original AppKit app's domain. Studio never modifies it.
char *studio_previous_profile(void) {
    @autoreleasepool {
        NSDictionary *old = [NSUserDefaults.standardUserDefaults persistentDomainForName:@"info.fensoft.rgbhub"];
        if (!old[@"effect"]) return NULL;
        NSMutableDictionary *outputs = [NSMutableDictionary dictionary];
        for (NSString *key in old) {
            if ([key hasPrefix:@"output."] && [old[key] isKindOfClass:NSNumber.class])
                outputs[[key substringFromIndex:7]] = @([old[key] boolValue]);
        }
        NSDictionary *backup = @{@"format": @"rgb-hub/macos", @"version": @1,
            @"effect": old[@"effect"], @"speed": old[@"speed"] ?: @1,
            @"brightness": old[@"brightness"] ?: @1, @"outputs": outputs};
        if (![NSJSONSerialization isValidJSONObject:backup]) return NULL;
        NSData *bytes = [NSJSONSerialization dataWithJSONObject:backup options:0 error:nil];
        return bytes ? strndup(bytes.bytes, bytes.length) : NULL;
    }
}
