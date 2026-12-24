// The capture thread owns one opaque handle. Async callbacks touch only
// Objective-C objects, never pointers into the Rust output buffer.
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <CoreMedia/CoreMedia.h>
#import <CoreVideo/CoreVideo.h>
#import <ColorSync/ColorSync.h>
#import <ScreenCaptureKit/ScreenCaptureKit.h>
#include <dlfcn.h>
#include <math.h>
#include <stdatomic.h>

// OS Stop Sharing is a withdrawal of consent, not a transient stream
// failure. The latch survives worker replacement, display and FPS changes.
static atomic_bool screenCancelled = false;
bool studio_screen_cancelled(void) { return atomic_load(&screenCancelled); }
void studio_screen_permission(bool allowed) { atomic_store(&screenCancelled, !allowed); }

bool studio_screen_uuid(CGDirectDisplayID display, uint8_t *bytes) {
    CFUUIDRef uuid = CGDisplayCreateUUIDFromDisplayID(display);
    if (!uuid) return false;
    CFUUIDBytes value = CFUUIDGetUUIDBytes(uuid);
    memcpy(bytes, &value, sizeof(value));
    CFRelease(uuid);
    return true;
}

API_AVAILABLE(macos(12.3))
@interface RGBScreen : NSObject <SCStreamOutput, SCStreamDelegate>
@property(nonatomic, strong) SCStream *stream;
@property(nonatomic, strong) NSData *latest;
@property(nonatomic) size_t width;
@property(nonatomic) size_t height;
@property(nonatomic) BOOL stopped;
@property(nonatomic) BOOL failed;
@end

@implementation RGBScreen
- (void)fail {
    @synchronized (self) { self.failed = YES; }
}

- (void)start:(CGDirectDisplayID)display fps:(uint8_t)fps {
    __weak RGBScreen *weak = self;
    [SCShareableContent getShareableContentExcludingDesktopWindows:NO
        onScreenWindowsOnly:YES completionHandler:^(SCShareableContent *content, NSError *error) {
        RGBScreen *owner = weak;
        if (!owner) return;
        SCDisplay *target = nil;
        for (SCDisplay *item in content.displays) {
            if (item.displayID == display) { target = item; break; }
        }
        if (error || !target || !CGPreflightScreenCaptureAccess()) {
            [owner fail];
            return;
        }
        SCContentFilter *filter = [[SCContentFilter alloc] initWithDisplay:target excludingWindows:@[]];
        SCStreamConfiguration *config = [SCStreamConfiguration new];
        config.width = owner.width;
        config.height = owner.height;
        if (@available(macOS 14.0, *)) {
            config.preservesAspectRatio = NO;
        } else {
            // Older versions automatically letterbox. Match the panel's
            // aspect ratio here, then map its small image to scene space.
            double scale = (double)MAX(owner.width, owner.height) / MAX(1, MAX(target.width, target.height));
            config.width = MAX(2, lround(target.width * scale));
            config.height = MAX(2, lround(target.height * scale));
        }
        config.pixelFormat = kCVPixelFormatType_32BGRA;
        config.minimumFrameInterval = CMTimeMake(1, fps);
        config.showsCursor = NO;
        config.queueDepth = 3; // ScreenCaptureKit minimum; consume each buffer immediately.
        SCStream *stream = [[SCStream alloc] initWithFilter:filter configuration:config delegate:owner];
        dispatch_queue_t queue = dispatch_queue_create("studio.screen", DISPATCH_QUEUE_SERIAL);
        if (![stream addStreamOutput:owner type:SCStreamOutputTypeScreen sampleHandlerQueue:queue error:NULL]) {
            [owner fail];
            return;
        }
        @synchronized (owner) {
            // The layer may have disappeared while SCShareableContent was loading.
            if (owner.stopped || studio_screen_cancelled()) return;
            owner.stream = stream;
            __weak SCStream *pending = stream;
            [stream startCaptureWithCompletionHandler:^(NSError *failure) {
                RGBScreen *running = weak;
                if (failure) [running fail];
                else {
                    // A stop requested while starting may precede the
                    // completion handler. Don't leave a late stream running.
                    @synchronized (running) {
                        if (!running || running.stopped) [pending stopCaptureWithCompletionHandler:nil];
                    }
                }
            }];
        }
    }];
}

- (void)stream:(SCStream *)stream didStopWithError:(NSError *)error {
    @synchronized (self) {
        if (self.stopped) return;
        if (error.code == SCStreamErrorUserStopped || error.code == SCStreamErrorUserDeclined) {
            studio_screen_permission(false);
        }
        self.failed = YES;
        self.latest = nil;
    }
}

- (void)stream:(SCStream *)stream didOutputSampleBuffer:(CMSampleBufferRef)sample
        ofType:(SCStreamOutputType)type {
    if (type != SCStreamOutputTypeScreen || !CMSampleBufferIsValid(sample)) return;
    NSArray *attachments = (__bridge NSArray *)CMSampleBufferGetSampleAttachmentsArray(sample, false);
    NSNumber *status = [attachments.firstObject objectForKey:SCStreamFrameInfoStatus];
    if (!status || status.integerValue == SCFrameStatusIdle) return;
    if (status.integerValue != SCFrameStatusComplete && status.integerValue != SCFrameStatusStarted) {
        [self fail];
        return;
    }
    CVPixelBufferRef buffer = CMSampleBufferGetImageBuffer(sample);
    if (!buffer || CVPixelBufferGetPixelFormatType(buffer) != kCVPixelFormatType_32BGRA ||
        CVPixelBufferLockBaseAddress(buffer, kCVPixelBufferLock_ReadOnly) != kCVReturnSuccess) return;
    const uint8_t *source = CVPixelBufferGetBaseAddress(buffer);
    size_t stride = CVPixelBufferGetBytesPerRow(buffer);
    size_t w = CVPixelBufferGetWidth(buffer), h = CVPixelBufferGetHeight(buffer);
    size_t width = self.width, height = self.height;
    if (source && w && h && stride >= 4 * w) {
        NSMutableData *image = [NSMutableData dataWithLength:4 * width * height];
        uint8_t *dest = image.mutableBytes;
        for (size_t y = 0; y < height; ++y) {
            const uint8_t *row = source + (y * (h - 1) / (height - 1)) * stride;
            if (w == width) memcpy(dest, row, 4 * width);
            else for (size_t x = 0; x < width; ++x) {
                memcpy(dest + 4 * x, row + 4 * (x * (w - 1) / (width - 1)), 4);
            }
            dest += 4 * width;
        }
        @synchronized (self) { if (!self.stopped) self.latest = image; }
    }
    CVPixelBufferUnlockBaseAddress(buffer, kCVPixelBufferLock_ReadOnly);
}
@end

// Only 12.0–12.2 lack ScreenCaptureKit. Resolve the legacy entry point at
// runtime: recent SDKs disallow calling CGDisplayCreateImage directly.
static int legacyFrame(CGDirectDisplayID display, size_t width, size_t height, void *pixels) {
    CGImageRef (*snapshot)(CGDirectDisplayID) =
        (CGImageRef (*)(CGDirectDisplayID))dlsym(RTLD_DEFAULT, "CGDisplayCreateImage");
    CGImageRef image = snapshot ? snapshot(display) : NULL;
    if (!image) return -1;
    CGColorSpaceRef space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    CGContextRef ctx = CGBitmapContextCreate(pixels, width, height, 8, 4 * width, space,
                                           kCGImageAlphaNoneSkipFirst | kCGBitmapByteOrder32Little);
    CGColorSpaceRelease(space);
    if (ctx) {
        CGContextDrawImage(ctx, CGRectMake(0, 0, width, height), image);
        CGContextRelease(ctx);
    }
    CGImageRelease(image);
    return ctx ? 1 : -1;
}

int studio_screen_next(void **state, CGDirectDisplayID display, uint8_t fps,
                       size_t width, size_t height, void *pixels) {
    @autoreleasepool {
        if (studio_screen_cancelled()) return -1;
        if (@available(macOS 12.3, *)) {
            RGBScreen *owner = (__bridge RGBScreen *)*state;
            if (!owner) {
                owner = [RGBScreen new];
                owner.width = width;
                owner.height = height;
                *state = (__bridge_retained void *)owner;
                [owner start:display fps:fps];
            }
            @synchronized (owner) {
                if (owner.failed) return -1;
                if (!owner.latest) return 0;
                memcpy(pixels, owner.latest.bytes, width * height * 4);
                owner.latest = nil;
                return 1;
            }
        } else {
            return legacyFrame(display, width, height, pixels);
        }
    }
}

void studio_screen_stop(void *state) {
    @autoreleasepool {
        if (@available(macOS 12.3, *)) {
            RGBScreen *owner = (__bridge_transfer RGBScreen *)state;
            SCStream *stream;
            @synchronized (owner) {
                owner.stopped = YES;
                stream = owner.stream;
                owner.stream = nil;
                owner.latest = nil;
            }
            [stream stopCaptureWithCompletionHandler:nil];
        }
    }
}
