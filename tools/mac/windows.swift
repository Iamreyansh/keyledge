// Test helper: lists this app's windows and the app in front.
import AppKit
print("front:", NSWorkspace.shared.frontmostApplication?.localizedName ?? "none", "screen:", NSScreen.main?.frame ?? .zero, "scale:", NSScreen.main?.backingScaleFactor ?? 0)
for w in CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]] where (w["kCGWindowOwnerName"] as? String)?.lowercased().contains("keyledge") == true {
  let b = w["kCGWindowBounds"] as! [String: Any]
  print(w["kCGWindowName"] ?? "-", "layer", w["kCGWindowLayer"]!, b["X"]!, b["Y"]!, b["Width"]!, b["Height"]!)
}
