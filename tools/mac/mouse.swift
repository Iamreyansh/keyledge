// Test helper: moves, clicks and drags the real mouse. mouse move|click|drag x y [x2 y2]
import CoreGraphics
import Foundation
let a = CommandLine.arguments, n = a.dropFirst(2).compactMap { Double($0) }
func go(_ t: CGEventType, _ p: CGPoint) { CGEvent(mouseEventSource: nil, mouseType: t, mouseCursorPosition: p, mouseButton: .left)?.post(tap: .cghidEventTap); usleep(16000) }
let from = CGEvent(source: nil)!.location, to = CGPoint(x: n[0], y: n[1])
for i in 1...20 { let k = Double(i) / 20; go(.mouseMoved, CGPoint(x: from.x + (to.x - from.x) * k, y: from.y + (to.y - from.y) * k)) }
if a[1] != "move" { go(.leftMouseDown, to); usleep(60000) }
var end = to
if a[1] == "drag" { end = CGPoint(x: n[2], y: n[3]); for i in 1...25 { let k = Double(i) / 25; go(.leftMouseDragged, CGPoint(x: to.x + (end.x - to.x) * k, y: to.y + (end.y - to.y) * k)) } }
if a[1] != "move" { go(.leftMouseUp, end) }
