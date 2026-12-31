// Prints the id of the largest on-screen window of an app, for `screencapture -l`.
// Usage: swift scripts/window-id.swift Selects [title]
import CoreGraphics
let want = CommandLine.arguments[1], title = CommandLine.arguments.dropFirst(2).first
let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as! [[String: Any]]
var best: (id: Int, area: Double)? = nil
for w in all where (w["kCGWindowOwnerName"] as? String) == want {
  if let t = title, !t.isEmpty, !((w["kCGWindowName"] as? String) ?? "").contains(t) { continue }
  let b = w["kCGWindowBounds"] as! [String: Double]
  let a = b["Width"]! * b["Height"]!
  if a > (best?.area ?? 0) { best = (w["kCGWindowNumber"] as! Int, a) }
}
if let b = best { print(b.id) }
