import AppKit
import CoreGraphics
import ImageIO
import UniformTypeIdentifiers
import CatCursorCore

/// Supports headless offline rendering flags for build-time app icon export and QA visual verification:
/// - `--export-icon <path.png> [size]`
/// - `--render-qa-sheet <path.png>`
@MainActor
private func handleUtilityFlagsIfPresent() -> Bool {
    let args = CommandLine.arguments
    if let idx = args.firstIndex(of: "--export-icon"), idx + 1 < args.count {
        let outPath = args[idx + 1]
        let size = (idx + 2 < args.count ? Int(args[idx + 2]) : nil) ?? 1024
        exportAppIconPNG(to: outPath, size: size)
        return true
    }
    if let idx = args.firstIndex(of: "--render-qa-sheet"), idx + 1 < args.count {
        exportVisualQASheet(to: args[idx + 1])
        return true
    }
    return false
}

private func writePNG(image: CGImage, to path: String) {
    let url = URL(fileURLWithPath: path)
    guard let dest = CGImageDestinationCreateWithURL(url as CFURL, UTType.png.identifier as CFString, 1, nil) else {
        fputs("Failed to create PNG destination at \(path)\n", stderr)
        exit(1)
    }
    CGImageDestinationAddImage(dest, image, nil)
    if !CGImageDestinationFinalize(dest) {
        fputs("Failed to write PNG at \(path)\n", stderr)
        exit(1)
    }
}

private func exportAppIconPNG(to path: String, size: Int) {
    let cs = CGColorSpaceCreateDeviceRGB()
    guard let ctx = CGContext(
        data: nil,
        width: size,
        height: size,
        bitsPerComponent: 8,
        bytesPerRow: size * 4,
        space: cs,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
    ) else { exit(1) }

    let s = CGFloat(size)
    let inset = s * 0.08
    let cardRect = CGRect(x: inset, y: inset, width: s - inset * 2, height: s - inset * 2)
    let cardPath = CGPath(roundedRect: cardRect, cornerWidth: s * 0.22, cornerHeight: s * 0.22, transform: nil)

    // Warm light macOS squircle backdrop matching the Cat cursor brand
    ctx.setFillColor(CGColor(srgbRed: 0.94, green: 0.94, blue: 0.925, alpha: 1.0))
    ctx.addPath(cardPath)
    ctx.fillPath()

    ctx.setStrokeColor(CGColor(srgbRed: 0.82, green: 0.82, blue: 0.80, alpha: 1.0))
    ctx.setLineWidth(max(2.0, s * 0.01))
    ctx.addPath(cardPath)
    ctx.strokePath()

    let pose = CatAnimations.evaluate(clip: .sit, progress: 0.1)
    CatRenderer.draw(
        in: ctx,
        rect: CGRect(x: 0, y: -s * 0.03, width: s, height: s),
        pose: pose,
        yaw: 0.20,
        pixelsPerUnit: Double(s) * 0.37,
        options: CatRenderer.RenderOptions(
            coat: .black,
            showBones: false,
            showShadow: true,
            showPlatform: false,
            stickerOutlineScale: 1.12
        )
    )

    guard let cgImg = ctx.makeImage() else { exit(1) }
    writePNG(image: cgImg, to: path)
}

private func exportVisualQASheet(to path: String) {
    let cols = 4
    let rows = 5
    let cell = 240
    let width = cols * cell
    let height = rows * cell
    let cs = CGColorSpaceCreateDeviceRGB()
    guard let ctx = CGContext(
        data: nil,
        width: width,
        height: height,
        bitsPerComponent: 8,
        bytesPerRow: width * 4,
        space: cs,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
    ) else { exit(1) }

    // Warm Cat cursor background
    ctx.setFillColor(CGColor(srgbRed: 0.918, green: 0.918, blue: 0.918, alpha: 1.0))
    ctx.fill(CGRect(x: 0, y: 0, width: width, height: height))

    enum QAPoseSource {
        case clip(CatClip, Double)
        case drowsySit
        case headTrack(Double)
        case rollStage(angle: Double, curl: Double, landing: Double)
    }

    let perchYaw = CatStateMachine.canonicalRestYaw
    let samples: [(source: QAPoseSource, yaw: Double, coat: CatCoat, bones: Bool, platform: Bool, showDot: Bool)] = [
        // Row 1: Sit -> Drowsy flat-lidded Sit -> Lie Down (drowsy loaf) -> Deep Sleep 1.55:1 loaf!
        (.clip(.sit, 0.15), perchYaw, .black, false, false, true),
        (.drowsySit, perchYaw, .black, false, false, true),
        (.clip(.lieDown, 0.78), perchYaw, .black, false, false, true),
        (.clip(.sleep, 0.35), perchYaw, .black, false, false, true),
        // Row 2: Gentle Wake-Up sequence (open eyes in loaf -> blissful closed-eyes stretch) + Fascinated Head-Track L & R!
        (.clip(.wakeUp, 0.14), perchYaw, .black, false, false, true),
        (.clip(.wakeUp, 0.60), perchYaw, .black, false, false, true),
        (.headTrack(-0.85), -0.15, .black, false, false, false),
        (.headTrack(0.85), -0.15, .black, false, false, false),
        // Row 3: Snappy Paw Clicks (Left windup, Left slap + white-halo sparks, Right windup, Right slap!)
        (.clip(.leftPaw, 0.22), perchYaw, .black, false, false, true),
        (.clip(.leftPaw, 0.44), perchYaw, .black, false, false, true),
        (.clip(.rightPaw, 0.22), perchYaw, .black, false, false, true),
        (.clip(.rightPaw, 0.44), perchYaw, .black, false, false, true),
        // Row 4: Both Paws airborne Y-hop -> Double Slam + Walk & Airborne Run!
        (.clip(.bothPaws, 0.24), perchYaw, .black, false, false, true),
        (.clip(.bothPaws, 0.46), perchYaw, .black, false, false, true),
        (.clip(.walk, 0.25), -1.25, .black, false, true, false),
        (.clip(.run, 0.50), -1.25, .black, false, true, false),
        // Row 5: 3D Roll + Orange Tabby Sleep, Left Slap, Drag!
        (.rollStage(angle: .pi * 0.65, curl: 1.0, landing: 0), -1.15, .black, false, false, false),
        (.clip(.sleep, 0.35), perchYaw, .orange, false, false, true),
        (.clip(.leftPaw, 0.44), perchYaw, .orange, false, false, true),
        (.clip(.drag, 0.25), -1.25, .orange, false, false, true)
    ]

    for (idx, s) in samples.enumerated() {
        let col = idx % cols
        let row = rows - 1 - (idx / cols)
        let rect = CGRect(x: col * cell, y: row * cell, width: cell, height: cell)
        let card = rect.insetBy(dx: 10, dy: 10)
        ctx.setFillColor(CGColor(srgbRed: 0.965, green: 0.965, blue: 0.953, alpha: 1.0))
        ctx.addPath(CGPath(roundedRect: card, cornerWidth: 20, cornerHeight: 20, transform: nil))
        ctx.fillPath()

        let ppu = 64.0
        var pose: CatPose
        let anchorClip: CatClip
        switch s.source {
        case .clip(let c, let p):
            pose = CatAnimations.evaluate(clip: c, progress: p)
            anchorClip = c
        case .drowsySit:
            pose = CatAnimations.evaluate(clip: .sit, progress: 0.15)
            pose.expression = .sleepy
            pose.headPitch += 0.06
            anchorClip = .sit
        case .headTrack(let hYaw):
            pose = CatAnimations.evaluate(clip: .idle, progress: 0.2)
            pose.headYaw = hYaw
            pose.headRoll = -hYaw * 0.14
            pose.chest.y -= 0.032
            anchorClip = .idle
        case .rollStage(let angle, let curl, let landing):
            pose = CatAnimations.evaluateRoll(angle: angle, curl: curl, landingBounce: landing)
            anchorClip = .roll
        }

        CatRenderer.draw(
            in: ctx,
            rect: card,
            pose: pose,
            yaw: s.yaw,
            pixelsPerUnit: ppu,
            options: CatRenderer.RenderOptions(
                coat: s.coat,
                showBones: s.bones,
                showShadow: true,
                showPlatform: s.platform,
                platformActiveDirection: s.platform ? 5 : nil
            )
        )

        if s.showDot {
            let offset = CatProjection.screenOffsetFromCenter(
                localPoint: CatProjection.pawContactAnchor(for: anchorClip),
                yaw: s.yaw,
                pixelsPerUnit: ppu
            )
            let pt = CGPoint(x: card.midX + offset.x, y: card.midY + offset.y)
            ctx.saveGState()
            let r: CGFloat = 6.0
            let dot = CGRect(x: pt.x - r, y: pt.y - r, width: r * 2, height: r * 2)
            ctx.setFillColor(CGColor(srgbRed: 0.02, green: 0.02, blue: 0.02, alpha: 0.96))
            ctx.setStrokeColor(CGColor(srgbRed: 1, green: 1, blue: 1, alpha: 0.98))
            ctx.setLineWidth(2.6)
            ctx.fillEllipse(in: dot)
            ctx.strokeEllipse(in: dot)
            ctx.restoreGState()
        }
    }

    guard let cgImg = ctx.makeImage() else { exit(1) }
    writePNG(image: cgImg, to: path)
}

if !handleUtilityFlagsIfPresent() {
    let app = NSApplication.shared
    let delegate = AppDelegate()
    app.delegate = delegate
    app.run()
}
