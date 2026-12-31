// Switches the main display to its largest mode up to 1920 wide. For build machines, which start small.
import CoreGraphics
let id = CGMainDisplayID()
let options = [kCGDisplayShowDuplicateLowResolutionModes: true] as CFDictionary
let modes = (CGDisplayCopyAllDisplayModes(id, options) as? [CGDisplayMode] ?? []).filter { $0.width <= 1920 }
print("Modes:", modes.map { "\($0.width)x\($0.height)@\($0.pixelWidth / max(1, $0.width))x" }.joined(separator: " "))
// Prefer Retina modes that fit the window, then size.
if let m = modes.max(by: { a, b in
  let score = { (m: CGDisplayMode) in (m.width >= 1240 && m.pixelWidth > m.width ? 10_000 : 0) + m.width }
  return score(a) < score(b)
}) { print("Set:", m.width, m.height, CGDisplaySetDisplayMode(id, m, nil).rawValue) }
