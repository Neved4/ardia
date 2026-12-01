#import "ArdiaInternal.h"

#include <cmath>

@interface NSWindow (ArdiaWindowDrag)
- (void)performWindowDragWithEvent:(NSEvent *)event;
@end

namespace ardia_host {

namespace {

struct PagePress {
  __strong NSEvent *down{};
  __weak NSWindow *window{};
  NSPoint start{};
  bool eligible{};
  bool enteringMove{};
  bool suppressRelease{};
};

PagePress gPress;
id gMonitor;
constexpr CGFloat kPageWindowDragBand = 54;
constexpr CGFloat kPageWindowDragDistance = 3;

void ClearPress() {
  gPress = PagePress{};
}

NSView *PageAt(NSWindow *window, NSPoint point) {
  NSView *frame = window.contentView.superview;
  NSView *hit = frame ? [frame hitTest:point] : nil;
  Class pageClass = NSClassFromString(@"RenderWidgetHostViewCocoa");
  for (NSView *view = hit; view; view = view.superview)
    if (pageClass && [view isKindOfClass:pageClass]) return view;
  return nil;
}

bool InPageBand(NSView *page, NSPoint point) {
  const NSPoint local = [page convertPoint:point fromView:nil];
  const CGFloat fromTop = page.isFlipped ? local.y - NSMinY(page.bounds) : NSMaxY(page.bounds) - local.y;
  return NSPointInRect(local, page.bounds) && fromTop >= 0 && fromTop < kPageWindowDragBand;
}

NSEvent *WatchPagePress(NSEvent *event) {
  if (gPress.enteringMove) {
    if (event.type == NSEventTypeLeftMouseUp) {
      gPress.suppressRelease = false;
      gPress.eligible = false;
      gPress.down = nil;
      return nil;
    }
    return event;
  }
  if (event.type == NSEventTypeLeftMouseDown) {
    // The Window Server may consume the drag's mouse-up instead of sending it
    // to the app. A new down means that gesture is over, so don't eat this click.
    ClearPress();
    NSWindow *window = event.window;
    if (!window || event.clickCount != 1 || event.modifierFlags & NSEventModifierFlagControl ||
        NSCursor.currentCursor != NSCursor.arrowCursor || !window.isMovable || window.styleMask & NSWindowStyleMaskFullScreen)
      return event;
    NSView *page = PageAt(window, event.locationInWindow);
    if (!page || page.isHiddenOrHasHiddenAncestor || page.alphaValue <= 0 || !InPageBand(page, event.locationInWindow)) return event;
    gPress.down = event;
    gPress.window = window;
    gPress.start = event.locationInWindow;
    gPress.eligible = true;
    return event;
  }
  if (gPress.suppressRelease && event.type == NSEventTypeLeftMouseUp) {
    ClearPress();
    return nil;
  }
  if (!gPress.eligible || event.window != gPress.window) {
    if (event.type == NSEventTypeLeftMouseUp) ClearPress();
    return event;
  }
  if (event.type == NSEventTypeLeftMouseUp) {
    ClearPress();
    return event;
  }
  if (event.type != NSEventTypeLeftMouseDragged) return event;
  if (hypot(event.locationInWindow.x - gPress.start.x, event.locationInWindow.y - gPress.start.y) <= kPageWindowDragDistance)
    return event;
  NSWindow *window = gPress.window;
  NSEvent *down = gPress.down;
  if (!window || !down) {
    ClearPress();
    return event;
  }
  gPress.enteringMove = true;
  gPress.suppressRelease = true;
  [ArdiaHost beginPressLoop:@"pageWindowDrag"];
  [window performWindowDragWithEvent:down];
  [ArdiaHost endPressLoop];
  gPress.enteringMove = false;
  gPress.eligible = false;
  gPress.down = nil;
  return nil;
}

}

void InstallPageWindowDrag() {
  if (gMonitor) return;
  gMonitor = [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskLeftMouseDown | NSEventMaskLeftMouseDragged | NSEventMaskLeftMouseUp
                                                   handler:^NSEvent *(NSEvent *event) {
                                                     return WatchPagePress(event);
                                                   }];
}

}
