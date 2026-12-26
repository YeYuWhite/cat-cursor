// Development-only motion authoring tool. Relies on upstream MIT-licensed evaluators.
// Serializes 70 rig controls (not pixels) as a compact little-endian i16 table.
// The shipped Windows program uses only Rust to interpolate, solve IK and draw.
import Foundation

var b = Data()
let yawVariants = [(CatClip.leftPaw, -Double.pi / 2), (.rightPaw, Double.pi / 2)]
let clips = CatClip.allCases.map { ($0, $0 == .leftPaw ? Double.pi / 2 : $0 == .rightPaw ? -Double.pi / 2 : -Double.pi / 4) } + yawVariants
for (clip, yaw) in clips {
    for k in 0...128 {
        let p = CatAnimations.evaluate(clip: clip, progress: Double(k)/128, yaw: yaw)
        let values = CatAnimations.exportChannels(p)
        precondition(values.count == 70)
        for v in values {
            precondition(v.isFinite && abs(v) < 256)
            var word = Int16((v*128).rounded()).littleEndian
            withUnsafeBytes(of: &word) { b.append(contentsOf: $0) }
        }
    }
}
try b.write(to: URL(fileURLWithPath:CommandLine.arguments[1]))
print("Generated \(b.count) bytes of rig channels")
