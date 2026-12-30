// Cocoa integration only. Slint/winit owns the application delegate and event loop.
#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>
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
@property(nonatomic) void (*wake)(void);
@property(nonatomic) BOOL tray;
@end

@implementation StudioMenu
- (instancetype)init {
    if ((self = [super init])) _pending = [NSMutableArray array];
    return self;
}

- (void)enqueue:(int)action {
    [_pending addObject:@(action)];
    if (_wake) _wake();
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
    for (NSNumber *command in @[@1, @2, @3, @5, @6, @4]) {
        NSInteger action = command.integerValue;
        if (action == 2 || action == 4) [menu addItem:NSMenuItem.separatorItem];
        NSMenuItem *item = [menu addItemWithTitle:@""
                                          action:@selector(selected:)
                                   keyEquivalent:action == 4 ? @"q" : @""];
        item.target = self;
        item.tag = action;
    }
    _item.menu = menu;
}
@end

static StudioMenu *menu;
static int lockFile = -1;

char *studio_foreground_app(void) {
    @autoreleasepool {
        NSRunningApplication *app = NSWorkspace.sharedWorkspace.frontmostApplication;
        if (app.processIdentifier == getpid()) return NULL;
        NSString *identifier = app.bundleIdentifier;
        return identifier.length ? strdup(identifier.UTF8String) : NULL;
    }
}

uint16_t studio_local_minute(void) {
    @autoreleasepool {
        NSDateComponents *time = [NSCalendar.currentCalendar
            components:NSCalendarUnitHour | NSCalendarUnitMinute fromDate:NSDate.date];
        return (uint16_t)(time.hour * 60 + time.minute);
    }
}

// Register only the configured chords; a hotkey does not need Input Monitoring.
static EventHandlerRef shortcutHandler;
enum { ShortcutTokens = 2 * 21 }; // Two registrations per Rust SHORTCUT_COUNT slot.
static EventHotKeyRef shortcuts[ShortcutTokens];
static OSStatus shortcutPressed(EventHandlerCallRef next, EventRef event, void *context) {
    (void)next;
    (void)context;
    EventHotKeyID hotkey;
    if (GetEventParameter(event, kEventParamDirectObject, typeEventHotKeyID, NULL,
                          sizeof(hotkey), NULL, &hotkey) != noErr ||
        hotkey.signature != 'RgbN') return eventNotHandledErr;
    [menu enqueue:100 + (int)hotkey.id];
    return noErr;
}

// Resolve letters in the selected keyboard layout, not just US QWERTY.
static int keyCodeForShortcut(uint8_t key) {
    switch (key) {
        case 33: return kVK_PageUp;
        case 34: return kVK_PageDown;
        case 37: return kVK_LeftArrow;
        case 38: return kVK_UpArrow;
        case 39: return kVK_RightArrow;
        case 40: return kVK_DownArrow;
        case 189: return kVK_ANSI_Minus;
        case 187: return kVK_ANSI_Equal;
    }
    static const int functions[] = {kVK_F1,kVK_F2,kVK_F3,kVK_F4,kVK_F5,kVK_F6,
                                    kVK_F7,kVK_F8,kVK_F9,kVK_F10,kVK_F11,kVK_F12};
    static const int digits[] = {kVK_ANSI_0,kVK_ANSI_1,kVK_ANSI_2,kVK_ANSI_3,kVK_ANSI_4,
                                 kVK_ANSI_5,kVK_ANSI_6,kVK_ANSI_7,kVK_ANSI_8,kVK_ANSI_9};
    if (key >= 112 && key <= 123) return functions[key - 112];
    if (key >= '0' && key <= '9') return digits[key - '0'];
    if (key < 'A' || key > 'Z') return -1;
    TISInputSourceRef source = TISCopyCurrentKeyboardLayoutInputSource();
    if (!source) return -1;
    CFDataRef data = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData);
    int result = -1;
    if (data) {
        const UCKeyboardLayout *layout = (const UCKeyboardLayout *)CFDataGetBytePtr(data);
        for (UInt16 code = 0; code < 128; ++code) {
            UInt32 dead = 0;
            UniChar text[4];
            UniCharCount length = 0;
            if (UCKeyTranslate(layout, code, kUCKeyActionDisplay, 0, LMGetKbdType(),
                               kUCKeyTranslateNoDeadKeysMask, &dead, 4, &length, text) == noErr &&
                length == 1 && (text[0] == key || text[0] == key + ('a' - 'A'))) {
                result = code;
                break;
            }
        }
    }
    CFRelease(source);
    return result;
}

bool studio_shortcut(int token, uint8_t modifiers, uint8_t key) {
    if (!menu || token < 1 || token > ShortcutTokens) return false;
    EventHotKeyRef *ref = &shortcuts[token - 1];
    if (!key) {
        if (*ref && UnregisterEventHotKey(*ref) != noErr) return false;
        *ref = NULL;
        return true;
    }
    int code = keyCodeForShortcut(key);
    if (code < 0 || *ref) return false;
    if (!shortcutHandler) {
        EventTypeSpec pressed = {kEventClassKeyboard, kEventHotKeyPressed};
        if (InstallApplicationEventHandler(shortcutPressed, 1, &pressed, NULL, &shortcutHandler)
            != noErr) return false;
    }
    UInt32 flags = (modifiers & 1 ? controlKey : 0) | (modifiers & 2 ? optionKey : 0) |
                   (modifiers & 4 ? shiftKey : 0) | (modifiers & 8 ? cmdKey : 0);
    EventHotKeyID hotkey = {'RgbN', (UInt32)token};
    EventHotKeyRef registered = NULL;
    if (RegisterEventHotKey(code, flags, hotkey, GetApplicationEventTarget(), 0,
                            &registered) != noErr) return false;
    *ref = registered;
    return true;
}

// A user LaunchAgent works on macOS 12 as well as newer versions. Write the
// arguments as an array, never a shell command. No bootstrap: next login only.
static NSString *const agentLabel = @"info.fensoft.rgbhub.studio.login";
static NSURL *loginAgentURL(void) {
    NSURL *library = [NSFileManager.defaultManager URLsForDirectory:NSLibraryDirectory
                                                          inDomains:NSUserDomainMask].firstObject;
    return [[library URLByAppendingPathComponent:@"LaunchAgents" isDirectory:YES]
            URLByAppendingPathComponent:[agentLabel stringByAppendingPathExtension:@"plist"]];
}

int studio_login_state(void) {
    @autoreleasepool {
        NSURL *url = loginAgentURL();
        if (!url) return -1;
        NSError *error = nil;
        NSDictionary *agent = [NSDictionary dictionaryWithContentsOfURL:url error:&error];
        if (!agent) return [error.domain isEqual:NSCocoaErrorDomain] &&
                            error.code == NSFileReadNoSuchFileError ? 0 : -1;
        NSString *exe = NSBundle.mainBundle.executablePath;
        if (!exe || ![agent[@"Label"] isEqual:agentLabel]) return 2;
        NSArray *args = agent[@"ProgramArguments"];
        return [args isEqual:@[exe]] || [args isEqual:@[exe, @"--tray"]] ? 1 : 2;
    }
}

bool studio_set_login(bool enabled, bool hidden) {
    @autoreleasepool {
        NSURL *url = loginAgentURL();
        NSFileManager *fm = NSFileManager.defaultManager;
        if (!url) return false;
        if (!enabled) return ![fm fileExistsAtPath:url.path] || [fm removeItemAtURL:url error:NULL];
        NSString *exe = NSBundle.mainBundle.executablePath;
        if (!exe || ![fm createDirectoryAtURL:url.URLByDeletingLastPathComponent
                    withIntermediateDirectories:YES attributes:nil error:NULL]) return false;
        NSDictionary *agent = @{@"Label":agentLabel, @"RunAtLoad":@YES,
                                @"ProgramArguments":hidden ? @[exe, @"--tray"] : @[exe]};
        return [agent writeToURL:url error:NULL];
    }
}

bool studio_install(bool tray, PowerCallback power, void (*wake)(void)) {
    @autoreleasepool {
        if (menu) return true;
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
        menu.wake = wake;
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
        for (int token = 1; token <= ShortcutTokens; ++token) studio_shortcut(token, 0, 0);
        if (shortcutHandler) RemoveEventHandler(shortcutHandler);
        shortcutHandler = NULL;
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

bool studio_input_settings(void) {
    @autoreleasepool {
        NSURL *url = [NSURL URLWithString:@"x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent"];
        return [NSWorkspace.sharedWorkspace openURL:url];
    }
}

void studio_open_url(const char *text) {
    @autoreleasepool {
        NSURL *url = [NSURL URLWithString:[NSString stringWithUTF8String:text]];
        if ([url.scheme.lowercaseString isEqualToString:@"https"])
            [NSWorkspace.sharedWorkspace openURL:url];
    }
}

int studio_choose_backup(bool save, unsigned char kind, char **path) {
    @autoreleasepool {
        NSSavePanel *panel = save ? NSSavePanel.savePanel : NSOpenPanel.openPanel;
        panel.allowedContentTypes = kind == 7 ? @[[UTType typeWithFilenameExtension:@"bin"], [UTType typeWithFilenameExtension:@"hex"]] :
            kind == 6 ? @[UTTypePNG, UTTypeJPEG, UTTypeGIF] :
            kind == 5 ? @[UTTypeHTML] :
            kind == 4 ? @[UTTypePNG, UTTypeSVG] :
            (kind == 1 ? @[UTTypePNG, UTTypeJPEG] : @[UTTypeJSON]);
        if (save) panel.nameFieldStringValue = kind == 3 ? @"RGB Nexus device.json" :
            (kind == 2 ? @"RGB Nexus layout.json" : @"RGB Nexus.json");
        if ([panel runModal] != NSModalResponseOK) return 0;
        const char *selected = panel.URL.fileSystemRepresentation;
        *path = selected ? strdup(selected) : NULL;
        return *path ? 1 : -1;
    }
}

void studio_free_path(char *path) {
    free(path);
}
