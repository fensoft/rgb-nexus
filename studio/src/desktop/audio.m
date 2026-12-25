// A private CoreAudio tap reads playback only, never the default microphone.
#import <Foundation/Foundation.h>
#import <CoreAudio/CoreAudio.h>
#import <CoreAudio/AudioHardwareTapping.h>
#import <CoreAudio/CATapDescription.h>
#import <os/lock.h>

bool studio_audio_supported(void) {
    if (@available(macOS 14.2, *)) return true;
    return false;
}

typedef struct {
    AudioObjectID tap;
    AudioDeviceID device;
    AudioDeviceIOProcID proc;
    os_unfair_lock lock;
    size_t count;
    float samples[4096 * 2];
} Playback;

void studio_audio_close(Playback *p) {
    if (p->proc) {
        AudioDeviceStop(p->device, p->proc);
        AudioDeviceDestroyIOProcID(p->device, p->proc);
    }
    if (p->device) AudioHardwareDestroyAggregateDevice(p->device);
    if (@available(macOS 14.2, *)) {
        if (p->tap) AudioHardwareDestroyProcessTap(p->tap);
    }
    free(p);
}

// Never wait, allocate, run the FFT or call into the UI on the audio thread.
static void append(Playback *p, const AudioBufferList *input) {
    if (!input || !input->mNumberBuffers) return;
    const AudioBuffer *a = input->mBuffers;
    bool planar = input->mNumberBuffers == 2 && a[0].mNumberChannels == 1
        && a[1].mNumberChannels == 1 && a[1].mData && a[1].mDataByteSize == a[0].mDataByteSize;
    if (!a->mData || (!planar && a->mNumberChannels != 2)) return;
    if (!os_unfair_lock_trylock(&p->lock)) return;
    size_t frames = MIN(4096 - p->count, a->mDataByteSize / (sizeof(float) * a->mNumberChannels));
    float *out = p->samples + 2 * p->count;
    if (planar) {
        for (size_t i = 0; i < frames; ++i) {
            out[2*i] = ((float *)a[0].mData)[i];
            out[2*i+1] = ((float *)a[1].mData)[i];
        }
    } else {
        memcpy(out, a->mData, 2 * frames * sizeof(float));
    }
    p->count += frames;
    os_unfair_lock_unlock(&p->lock);
}

size_t studio_audio_read(Playback *p, float *out, size_t capacity) {
    os_unfair_lock_lock(&p->lock);
    size_t n = MIN(capacity, p->count * 2);
    memcpy(out, p->samples, n * sizeof(float));
    p->count = 0;
    os_unfair_lock_unlock(&p->lock);
    return n;
}

Playback *studio_audio_open(double *rate) {
    if (@available(macOS 14.2, *)) {
        @autoreleasepool {
            CATapDescription *desc = [[CATapDescription alloc] initStereoGlobalTapButExcludeProcesses:@[]];
            desc.name = @"RGB Nexus Studio";
            desc.privateTap = YES;
            desc.muteBehavior = CATapUnmuted;
            Playback *p = calloc(1, sizeof(Playback));
            if (!p) return NULL;
            p->lock = (os_unfair_lock)OS_UNFAIR_LOCK_INIT;
            NSDictionary *config = @{
                @kAudioAggregateDeviceNameKey: @"RGB Nexus Playback",
                @kAudioAggregateDeviceUIDKey: NSUUID.UUID.UUIDString,
                @kAudioAggregateDeviceIsPrivateKey: @YES,
                @kAudioAggregateDeviceTapAutoStartKey: @YES,
                @kAudioAggregateDeviceTapListKey: @[@{
                    @kAudioSubTapUIDKey: desc.UUID.UUIDString,
                    @kAudioSubTapDriftCompensationKey: @YES
                }]
            };
            AudioObjectPropertyAddress addr = { kAudioDevicePropertyNominalSampleRate,
                kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
            UInt32 size = sizeof(*rate);
            OSStatus status = AudioHardwareCreateProcessTap(desc, &p->tap);
            if (!status) status = AudioHardwareCreateAggregateDevice((__bridge CFDictionaryRef)config, &p->device);
            if (!status) status = AudioObjectGetPropertyData(p->device, &addr, 0, NULL, &size, rate);
            if (!status) status = AudioDeviceCreateIOProcIDWithBlock(&p->proc, p->device, NULL,
                ^(const AudioTimeStamp *now, const AudioBufferList *input, const AudioTimeStamp *inTime,
                  AudioBufferList *output, const AudioTimeStamp *outTime) {
                    (void)now; (void)inTime; (void)output; (void)outTime;
                    append(p, input);
                });
            if (!status) status = AudioDeviceStart(p->device, p->proc);
            if (!status && *rate > 0) return p;
            NSLog(@"RGB Nexus: cannot start system audio (%d)", (int)status);
            studio_audio_close(p);
        }
    }
    return NULL;
}
