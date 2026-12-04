// Post pixel-unit scroll-wheel events (what a trackpad sends) at a screen point.
// Usage: swift scroll.swift <screen-x> <screen-y> <dy-per-event> <events>
// Negative dy scrolls the content up (toward the end of the document).
import CoreGraphics
import Foundation
let a = CommandLine.arguments
guard a.count == 5, let x = Double(a[1]), let y = Double(a[2]), let dy = Int32(a[3]), let n = Int(a[4]) else {
    FileHandle.standardError.write("usage: scroll.swift x y dy events\n".data(using: .utf8)!); exit(2)
}
let p = CGPoint(x: x, y: y)
CGEvent(mouseEventSource: nil, mouseType: .mouseMoved, mouseCursorPosition: p, mouseButton: .left)?.post(tap: .cghidEventTap)
usleep(150_000)
for _ in 0..<n {
    let e = CGEvent(scrollWheelEvent2Source: nil, units: .pixel, wheelCount: 1, wheel1: dy, wheel2: 0, wheel3: 0)
    e?.location = p
    e?.post(tap: .cghidEventTap)
    usleep(16_000)
}
