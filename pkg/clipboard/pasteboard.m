// NSPasteboard text operations from arboard's osx.rs. Each returned handle
// owns one retain across the autorelease pool until Blood hands it back.
#import <AppKit/AppKit.h>

uintptr_t red_pasteboard_general(void) {
    @autoreleasepool {
        // Can be nil for a daemon without a logged-in user.
        return (uintptr_t)CFBridgingRetain([NSPasteboard generalPasteboard]);
    }
}

void red_pasteboard_close(uintptr_t handle) {
    @autoreleasepool {
        (void)CFBridgingRelease((void *)handle);
    }
}

// Return 1 for a snapshot, 0 for no text, -1 for an AppKit error.
int red_pasteboard_read(uintptr_t handle, uintptr_t *snapshot, size_t *length) {
    @autoreleasepool {
        NSPasteboard *board = (__bridge NSPasteboard *)(void *)handle;
        NSArray *items = board.pasteboardItems;
        if (!items) return -1;

        // Asking the board directly would concatenate all strings.
        for (NSPasteboardItem *item in items) {
            NSString *text = [item stringForType:NSPasteboardTypeString];
            if (!text) continue;
            NSData *data = [text dataUsingEncoding:NSUTF8StringEncoding];
            if (!data) return -1;
            *length = data.length;
            *snapshot = (uintptr_t)CFBridgingRetain(data);
            return 1;
        }
        return 0;
    }
}

void red_pasteboard_take(uintptr_t snapshot, void *out, size_t length) {
    @autoreleasepool {
        NSData *data = CFBridgingRelease((void *)snapshot);
        if (length) [data getBytes:out length:length];
    }
}

@interface RedPicture : NSObject {
@public
    dispatch_semaphore_t done;
    int status;
    uint32_t width, height;
    NSData *pixels;
}
@end

@implementation RedPicture
@end

// Return 1 with RGBA pixels, 0 for no picture, -1 for a damaged one.
static int read_picture(NSPasteboard *board, RedPicture *picture) {
    @autoreleasepool {
        // Every program that copies a picture offers TIFF, or the system converts it.
        NSData *tiff = [board dataForType:NSPasteboardTypeTIFF];
        if (!tiff) return 0;
        CGImageRef image = [NSBitmapImageRep imageRepWithData:tiff].CGImage;
        size_t w = image ? CGImageGetWidth(image) : 0, h = image ? CGImageGetHeight(image) : 0;
        if (!w || !h || w > UINT32_MAX || h > UINT32_MAX || w > SIZE_MAX / 4 / h) return -1;

        // arboard keeps the samples as they are, so convert only what isn't RGB.
        CGColorSpaceRef space = CGImageGetColorSpace(image);
        BOOL is_rgb = space && CGColorSpaceGetModel(space) == kCGColorSpaceModelRGB && CGColorSpaceSupportsOutput(space);
        space = is_rgb ? CGColorSpaceRetain(space) : CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
        NSMutableData *pixels = [NSMutableData dataWithLength:w * h * 4];
        CGContextRef context = !pixels ? NULL : CGBitmapContextCreate(
            pixels.mutableBytes, w, h, 8, w * 4, space, kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big);
        CGColorSpaceRelease(space);
        if (!context) return -1;
        CGContextSetBlendMode(context, kCGBlendModeCopy);
        CGContextDrawImage(context, CGRectMake(0, 0, w, h), image);
        CGContextRelease(context);

        // A PNG has the full color also where a pixel is partly transparent.
        uint8_t *pixel = pixels.mutableBytes;
        for (uint8_t *end = pixel + w * h * 4; pixel < end; pixel += 4) {
            unsigned alpha = pixel[3];
            if (alpha == 0 || alpha == 255) continue;
            for (int i = 0; i < 3; i++) pixel[i] = (uint8_t)MIN(255u, (pixel[i] * 255u + alpha / 2) / alpha);
        }
        picture->width = (uint32_t)w;
        picture->height = (uint32_t)h;
        picture->pixels = pixels;
        return 1;
    }
}

// Reads on a thread of its own, because AppKit waits for the program that has the picture, and nothing can interrupt it.
// The thread keeps what it needs, so the caller can close the board and the returned handle at any time.
uintptr_t red_pasteboard_start_picture(uintptr_t handle) {
    @autoreleasepool {
        NSPasteboard *board = (__bridge NSPasteboard *)(void *)handle;
        RedPicture *picture = [RedPicture new];
        picture->done = dispatch_semaphore_create(0);
        dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
            picture->status = read_picture(board, picture);
            dispatch_semaphore_signal(picture->done);
        });
        return (uintptr_t)CFBridgingRetain(picture);
    }
}

// Return 2 if the picture isn't there after this time, otherwise like read_picture. Don't call it again after that.
int red_pasteboard_wait_picture(
    uintptr_t handle, uint64_t timeout_ns, uintptr_t *snapshot, uint32_t *width, uint32_t *height) {
    @autoreleasepool {
        RedPicture *picture = (__bridge RedPicture *)(void *)handle;
        if (dispatch_semaphore_wait(picture->done, dispatch_time(DISPATCH_TIME_NOW, (int64_t)timeout_ns))) return 2;
        if (picture->status != 1) return picture->status;
        *width = picture->width;
        *height = picture->height;
        *snapshot = (uintptr_t)CFBridgingRetain(picture->pixels);
        return 1;
    }
}

int red_pasteboard_write(uintptr_t handle, const void *bytes, size_t length) {
    @autoreleasepool {
        NSPasteboard *board = (__bridge NSPasteboard *)(void *)handle;
        NSString *text = [[NSString alloc] initWithBytes:bytes
                                                length:length
                                              encoding:NSUTF8StringEncoding];
        if (!text) return 0;
        [board clearContents];
        return [board writeObjects:@[text]];
    }
}
