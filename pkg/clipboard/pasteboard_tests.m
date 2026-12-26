// Test fixtures for arboard's osx.rs. No connection to the general pasteboard.
#import <AppKit/AppKit.h>
#include <stdatomic.h>

// A headless host has no pasteboard server. Exercise the same bridge with
// local AppKit items, including the conversion from NSString to an item.
@interface RedLocalBoard : NSObject
@property(copy) NSArray *pasteboardItems;
@end

@implementation RedLocalBoard
- (NSInteger)clearContents {
    self.pasteboardItems = @[];
    return 0;
}

- (NSData *)dataForType:(NSPasteboardType)type {
    for (NSPasteboardItem *item in self.pasteboardItems) {
        NSData *data = [item dataForType:type];
        if (data) return data;
    }
    return nil;
}

- (BOOL)writeObjects:(NSArray *)objects {
    NSMutableArray *items = [NSMutableArray array];
    for (id object in objects) {
        if ([object isKindOfClass:[NSString class]]) {
            NSPasteboardItem *item = [NSPasteboardItem new];
            if (![item setString:object forType:NSPasteboardTypeString]) return NO;
            [items addObject:item];
        } else {
            [items addObject:object];
        }
    }
    self.pasteboardItems = items;
    return YES;
}
@end

// Another program that takes three seconds to deliver its picture.
@interface RedSlowBoard : RedLocalBoard
@end

static atomic_int slow_reads;

@implementation RedSlowBoard
- (NSData *)dataForType:(NSPasteboardType)type {
    [NSThread sleepForTimeInterval:3];
    NSData *data = [super dataForType:type];
    atomic_fetch_add(&slow_reads, 1);
    return data;
}
@end

uintptr_t red_pasteboard_slow(void) {
    @autoreleasepool {
        RedSlowBoard *board = [RedSlowBoard new];
        [board clearContents];
        return (uintptr_t)CFBridgingRetain(board);
    }
}

int red_pasteboard_slow_reads(void) { return atomic_load(&slow_reads); }

uintptr_t red_pasteboard_local(void) {
    @autoreleasepool {
        RedLocalBoard *board = [RedLocalBoard new];
        [board clearContents];
        return (uintptr_t)CFBridgingRetain(board);
    }
}

uintptr_t red_pasteboard_unique(void) {
    @autoreleasepool {
        return (uintptr_t)CFBridgingRetain([NSPasteboard pasteboardWithUniqueName]);
    }
}

void red_pasteboard_release_unique(uintptr_t handle) {
    @autoreleasepool {
        NSPasteboard *board = (__bridge NSPasteboard *)(void *)handle;
        [board releaseGlobally];
    }
}

// Two pixels: an opaque one and one that is half transparent. Or bytes that are no TIFF.
int red_pasteboard_picture(uintptr_t handle, int damaged) {
    @autoreleasepool {
        NSPasteboard *board = (__bridge NSPasteboard *)(void *)handle;
        NSBitmapImageRep *rep = [[NSBitmapImageRep alloc]
            initWithBitmapDataPlanes:NULL pixelsWide:2 pixelsHigh:1 bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES
            isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bitmapFormat:NSBitmapFormatAlphaNonpremultiplied
            bytesPerRow:8 bitsPerPixel:32];
        const uint8_t pixels[8] = {10, 20, 30, 255, 200, 100, 0, 128};
        memcpy(rep.bitmapData, pixels, sizeof pixels);
        NSData *data = damaged ? [@"no picture" dataUsingEncoding:NSUTF8StringEncoding] : rep.TIFFRepresentation;
        NSPasteboardItem *item = [NSPasteboardItem new];
        if (!data || ![item setData:data forType:NSPasteboardTypeTIFF]) return 0;
        [board clearContents];
        return [board writeObjects:@[item]];
    }
}

int red_pasteboard_items(uintptr_t handle, int with_text) {
    @autoreleasepool {
        NSPasteboard *board = (__bridge NSPasteboard *)(void *)handle;
        NSPasteboardItem *other = [NSPasteboardItem new];
        if (![other setData:[NSData data] forType:@"org.red.test"]) return 0;
        [board clearContents];
        NSArray *items = with_text ? @[other, @"first", @"second"] : @[other];
        return [board writeObjects:items];
    }
}
