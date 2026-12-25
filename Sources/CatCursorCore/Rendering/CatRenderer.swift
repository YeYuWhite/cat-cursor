import Foundation
import CoreGraphics
import CoreText

/// Palette specification for each cat coat variant.
public struct CatPalette: Sendable {
    public let coatFill: CGColor
    public let limbBackShade: CGColor
    public let creaseHighlight: CGColor
    public let stripeColor: CGColor?
    public let bellyAccent: CGColor?
    public let pawMittenColor: CGColor?
    public let earInnerColor: CGColor?
    public let eyeRingStyle: Bool // true = hollow amber ring (black/tuxedo), false = dark pupil with crisp rim
    public let eyePrimary: CGColor
    public let eyeRim: CGColor
    public let happyArcColor: CGColor
    public let stickerOutline: CGColor

    public static func palette(for coat: CatCoat) -> CatPalette {
        let white = CGColor(srgbRed: 0.99, green: 0.99, blue: 0.98, alpha: 1.0)
        let amber = CGColor(srgbRed: 0.914, green: 0.710, blue: 0.227, alpha: 1.0) // #e9b53a
        switch coat {
        case .black:
            return CatPalette(
                coatFill: CGColor(srgbRed: 0.035, green: 0.035, blue: 0.038, alpha: 1.0),
                limbBackShade: CGColor(srgbRed: 0.015, green: 0.015, blue: 0.018, alpha: 1.0),
                creaseHighlight: CGColor(srgbRed: 1.0, green: 1.0, blue: 1.0, alpha: 0.14),
                stripeColor: nil,
                bellyAccent: nil,
                pawMittenColor: nil,
                earInnerColor: nil,
                eyeRingStyle: true,
                eyePrimary: amber,
                eyeRim: amber,
                happyArcColor: amber,
                stickerOutline: white
            )
        case .orange:
            return CatPalette(
                coatFill: CGColor(srgbRed: 0.910, green: 0.518, blue: 0.180, alpha: 1.0), // #e8842e
                limbBackShade: CGColor(srgbRed: 0.815, green: 0.435, blue: 0.135, alpha: 1.0),
                creaseHighlight: CGColor(srgbRed: 0.68, green: 0.30, blue: 0.07, alpha: 0.35),
                stripeColor: CGColor(srgbRed: 0.735, green: 0.340, blue: 0.085, alpha: 0.92),
                bellyAccent: CGColor(srgbRed: 0.985, green: 0.940, blue: 0.865, alpha: 1.0),
                pawMittenColor: CGColor(srgbRed: 0.988, green: 0.960, blue: 0.915, alpha: 1.0),
                earInnerColor: CGColor(srgbRed: 0.96, green: 0.72, blue: 0.62, alpha: 0.65),
                eyeRingStyle: false,
                eyePrimary: CGColor(srgbRed: 0.12, green: 0.07, blue: 0.04, alpha: 1.0),
                eyeRim: CGColor(srgbRed: 0.99, green: 0.98, blue: 0.95, alpha: 0.95),
                happyArcColor: CGColor(srgbRed: 0.24, green: 0.12, blue: 0.05, alpha: 1.0),
                stickerOutline: white
            )
        case .tuxedo:
            return CatPalette(
                coatFill: CGColor(srgbRed: 0.05, green: 0.05, blue: 0.055, alpha: 1.0),
                limbBackShade: CGColor(srgbRed: 0.02, green: 0.02, blue: 0.025, alpha: 1.0),
                creaseHighlight: CGColor(srgbRed: 1.0, green: 1.0, blue: 1.0, alpha: 0.15),
                stripeColor: nil,
                bellyAccent: CGColor(srgbRed: 0.965, green: 0.965, blue: 0.955, alpha: 1.0),
                pawMittenColor: CGColor(srgbRed: 0.97, green: 0.97, blue: 0.96, alpha: 1.0),
                earInnerColor: nil,
                eyeRingStyle: true,
                eyePrimary: amber,
                eyeRim: amber,
                happyArcColor: amber,
                stickerOutline: white
            )
        case .white:
            return CatPalette(
                coatFill: CGColor(srgbRed: 0.975, green: 0.968, blue: 0.948, alpha: 1.0),
                limbBackShade: CGColor(srgbRed: 0.89, green: 0.88, blue: 0.855, alpha: 1.0),
                creaseHighlight: CGColor(srgbRed: 0.62, green: 0.60, blue: 0.56, alpha: 0.35),
                stripeColor: nil,
                bellyAccent: nil,
                pawMittenColor: nil,
                earInnerColor: CGColor(srgbRed: 0.96, green: 0.74, blue: 0.76, alpha: 0.72),
                eyeRingStyle: false,
                eyePrimary: CGColor(srgbRed: 0.16, green: 0.38, blue: 0.58, alpha: 1.0),
                eyeRim: CGColor(srgbRed: 0.10, green: 0.10, blue: 0.12, alpha: 0.85),
                happyArcColor: CGColor(srgbRed: 0.25, green: 0.24, blue: 0.22, alpha: 1.0),
                stickerOutline: CGColor(srgbRed: 0.16, green: 0.16, blue: 0.16, alpha: 0.18)
            )
        case .gray:
            return CatPalette(
                coatFill: CGColor(srgbRed: 0.525, green: 0.545, blue: 0.575, alpha: 1.0),
                limbBackShade: CGColor(srgbRed: 0.42, green: 0.44, blue: 0.47, alpha: 1.0),
                creaseHighlight: CGColor(srgbRed: 1.0, green: 1.0, blue: 1.0, alpha: 0.18),
                stripeColor: CGColor(srgbRed: 0.30, green: 0.32, blue: 0.36, alpha: 0.88),
                bellyAccent: CGColor(srgbRed: 0.86, green: 0.87, blue: 0.88, alpha: 1.0),
                pawMittenColor: CGColor(srgbRed: 0.90, green: 0.91, blue: 0.92, alpha: 1.0),
                earInnerColor: CGColor(srgbRed: 0.84, green: 0.68, blue: 0.70, alpha: 0.55),
                eyeRingStyle: false,
                eyePrimary: CGColor(srgbRed: 0.14, green: 0.16, blue: 0.12, alpha: 1.0),
                eyeRim: CGColor(srgbRed: 0.88, green: 0.85, blue: 0.48, alpha: 0.95),
                happyArcColor: CGColor(srgbRed: 0.16, green: 0.17, blue: 0.18, alpha: 1.0),
                stickerOutline: white
            )
        }
    }
}

/// High-DPI CoreGraphics procedural sticker renderer for the 3D articulated cat.
public enum CatRenderer {
    public struct RenderOptions: Sendable {
        public var coat: CatCoat
        public var showBones: Bool
        public var showShadow: Bool
        public var showPlatform: Bool
        public var platformActiveDirection: Int? // 0..7 compass dots for Mechanism view
        public var stickerOutlineScale: Double

        public init(
            coat: CatCoat = .black,
            showBones: Bool = false,
            showShadow: Bool = true,
            showPlatform: Bool = false,
            platformActiveDirection: Int? = nil,
            stickerOutlineScale: Double = 1.0
        ) {
            self.coat = coat
            self.showBones = showBones
            self.showShadow = showShadow
            self.showPlatform = showPlatform
            self.platformActiveDirection = platformActiveDirection
            self.stickerOutlineScale = stickerOutlineScale
        }
    }

    private enum DrawPartKind {
        case tail
        case leg(isFront: Bool, isLeft: Bool)
        case torso
        case head
        case ear(isLeft: Bool)
    }

    private struct DepthPart {
        let depth: Double
        let kind: DrawPartKind
    }

    /// Renders the cat pose into `ctx` (CoreGraphics Y-up coordinate space).
    /// - Parameters:
    ///   - ctx: Target CoreGraphics context.
    ///   - rect: Bounding box in points.
    ///   - pose: Evaluated 3D pose from `CatAnimations`.
    ///   - yaw: Facing yaw in radians (`0` = facing viewer / South, `+π/2` = East, `-π/2` = West, `π` = North).
    ///   - pixelsPerUnit: Visual scale of the cat (typically ~34pt for cursor, ~110pt for Mechanism preview).
    ///   - options: Coat, bones, shadow, and platform options.
    public static func draw(
        in ctx: CGContext,
        rect: CGRect,
        pose: CatPose,
        yaw: Double,
        pixelsPerUnit: Double,
        options: RenderOptions = RenderOptions()
    ) {
        ctx.saveGState()
        defer { ctx.restoreGState() }

        let palette = CatPalette.palette(for: options.coat)
        let totalYaw = yaw + pose.extraYaw
        let anchorY = rect.midY - CGFloat(pixelsPerUnit * CatProjection.renderAnchorYFactor)
        let proj = CatProjection(
            center: CGPoint(x: rect.midX, y: anchorY),
            pixelsPerUnit: pixelsPerUnit,
            yaw: totalYaw,
            bodyRoll: pose.bodyRoll,
            bodyPitch: pose.bodyPitch,
            rootOffset: pose.rootOffset
        )

        // 0. Optional turntable platform (used in Mechanism inspector)
        if options.showPlatform {
            drawPlatform(in: ctx, proj: proj, pixelsPerUnit: pixelsPerUnit, activeDir: options.platformActiveDirection)
        }

        // 1. Soft radial-gradient ground contact shadow
        if options.showShadow {
            drawGroundShadow(in: ctx, proj: proj, pose: pose, pixelsPerUnit: pixelsPerUnit)
        }

        // Sleek, crisp die-cut white sticker rim matching the original (~0.050 * ppu)
        let outlinePx = CGFloat(max(1.4, pixelsPerUnit * 0.050 * options.stickerOutlineScale))

        // 2. Pass 1: Unified crisp white die-cut sticker outline behind all geometry (including 3D Roll!)
        drawStickerOutline(in: ctx, proj: proj, pose: pose, palette: palette, ppu: pixelsPerUnit, outlinePx: outlinePx)

        // 3. Pass 2: Depth-sorted body parts, tabby markings, ears & facial features
        drawDepthSortedBody(in: ctx, proj: proj, pose: pose, palette: palette, ppu: pixelsPerUnit)

        // 4. Pass 3: Foreground comic FX (MEOW! bubble, Purr hearts/arcs, Dizzy stars, Zzz, Loading dots, Swat sparks)
        drawFX(in: ctx, proj: proj, pose: pose, palette: palette, ppu: pixelsPerUnit)

        // 5. Pass 4: Optional colorful 3D bone rig overlay (`Show bones`)
        if options.showBones {
            drawBonesOverlay(in: ctx, proj: proj, pose: pose, ppu: pixelsPerUnit)
        }
    }

    // MARK: - Platform & Shadow

    private static func drawPlatform(in ctx: CGContext, proj: CatProjection, pixelsPerUnit: Double, activeDir: Int?) {
        let baseCenter = proj.projectWorld(Vec3(0, 0.0, 0)).point
        let rx = CGFloat(pixelsPerUnit * 1.48)
        let ry = CGFloat(pixelsPerUnit * 0.46)
        let discRect = CGRect(x: baseCenter.x - rx, y: baseCenter.y - ry, width: rx * 2, height: ry * 2)

        ctx.saveGState()
        ctx.setFillColor(CGColor(srgbRed: 0.87, green: 0.87, blue: 0.855, alpha: 0.72))
        ctx.fillEllipse(in: discRect)

        // 8 directional rim dots matching the Mechanism turntable
        let compassYaws: [Double] = [
            -3 * .pi / 4, .pi, 3 * .pi / 4,
            -.pi / 2,          .pi / 2,
            -.pi / 4,     0,   .pi / 4
        ]
        for (idx, a) in compassYaws.enumerated() {
            let worldPt = Vec3(sin(a) * 1.18, 0.01, cos(a) * 1.18)
            let p = proj.projectWorld(worldPt).point
            let isActive = (activeDir == idx)
            let dotRx = CGFloat(pixelsPerUnit * (isActive ? 0.075 : 0.042))
            let dotRy = dotRx * 0.52
            ctx.setFillColor(
                isActive
                    ? CGColor(srgbRed: 0.914, green: 0.710, blue: 0.227, alpha: 1.0)
                    : CGColor(srgbRed: 0.72, green: 0.72, blue: 0.70, alpha: 0.75)
            )
            ctx.fillEllipse(in: CGRect(x: p.x - dotRx, y: p.y - dotRy, width: dotRx * 2, height: dotRy * 2))
        }
        ctx.restoreGState()
    }

    private static func drawGroundShadow(in ctx: CGContext, proj: CatProjection, pose: CatPose, pixelsPerUnit: Double) {
        let pPelvis = proj.projectWorld(Vec3(proj.toWorld(pose.pelvis).x, 0.01, proj.toWorld(pose.pelvis).z)).point
        let pChest = proj.projectWorld(Vec3(proj.toWorld(pose.chest).x, 0.01, proj.toWorld(pose.chest).z)).point
        let pHeadG = proj.projectWorld(Vec3(proj.toWorld(pose.head).x, 0.01, proj.toWorld(pose.head).z)).point
        let isLoafing = (pose.expression == .asleep || pose.fx.sleepZAlpha > 0.05)
        let mid = isLoafing
            ? CGPoint(x: (pPelvis.x + pHeadG.x) * 0.5, y: (pPelvis.y + pHeadG.y) * 0.5 - CGFloat(pixelsPerUnit * 0.04))
            : CGPoint(x: (pPelvis.x + pChest.x) * 0.5, y: (pPelvis.y + pChest.y) * 0.5 - CGFloat(pixelsPerUnit * 0.02))
        let heightLift = max(0, pose.rootOffset.y)
        let scaleShrink = max(0.56, 1.0 - heightLift * 1.35)
        let loafWidthBoost = isLoafing ? 1.18 : 1.0
        let rx = CGFloat(pixelsPerUnit * 0.72 * loafWidthBoost * scaleShrink)
        let ry = CGFloat(pixelsPerUnit * 0.25 * scaleShrink)
        let peakAlpha = CGFloat(0.16 * scaleShrink)

        let cs = CGColorSpaceCreateDeviceRGB()
        let colors: [CGColor] = [
            CGColor(srgbRed: 0, green: 0, blue: 0, alpha: peakAlpha),
            CGColor(srgbRed: 0, green: 0, blue: 0, alpha: peakAlpha * 0.45),
            CGColor(srgbRed: 0, green: 0, blue: 0, alpha: 0.0)
        ]
        let locations: [CGFloat] = [0.0, 0.55, 1.0]
        guard let grad = CGGradient(colorsSpace: cs, colors: colors as CFArray, locations: locations) else { return }

        ctx.saveGState()
        ctx.translateBy(x: mid.x, y: mid.y)
        ctx.scaleBy(x: 1.0, y: ry / max(1.0, rx))
        ctx.drawRadialGradient(
            grad,
            startCenter: .zero,
            startRadius: 0,
            endCenter: .zero,
            endRadius: rx,
            options: [.drawsBeforeStartLocation]
        )
        ctx.restoreGState()
    }

    // MARK: - Unified Die-Cut White Sticker Outline

    private static func drawStickerOutline(
        in ctx: CGContext,
        proj: CatProjection,
        pose: CatPose,
        palette: CatPalette,
        ppu: Double,
        outlinePx: CGFloat
    ) {
        ctx.saveGState()
        let outlineColor = palette.stickerOutline
        ctx.setFillColor(outlineColor)
        ctx.setStrokeColor(outlineColor)
        ctx.setLineCap(.round)
        ctx.setLineJoin(.round)

        // Tail expanded
        drawTailStroke(in: ctx, proj: proj, pose: pose, ppu: ppu, extraRadius: outlinePx, color: outlineColor)

        // 4 Legs expanded
        drawLegGeometry(in: ctx, proj: proj, root: pose.flShoulder, mid: pose.flElbow, paw: pose.flPaw, ppu: ppu, baseR: 0.095, pawR: 0.105, extraR: outlinePx, color: outlineColor)
        drawLegGeometry(in: ctx, proj: proj, root: pose.frShoulder, mid: pose.frElbow, paw: pose.frPaw, ppu: ppu, baseR: 0.095, pawR: 0.105, extraR: outlinePx, color: outlineColor)
        drawLegGeometry(in: ctx, proj: proj, root: pose.blHip, mid: pose.blKnee, paw: pose.blPaw, ppu: ppu, baseR: 0.115, pawR: 0.105, extraR: outlinePx, color: outlineColor)
        drawLegGeometry(in: ctx, proj: proj, root: pose.brHip, mid: pose.brKnee, paw: pose.brPaw, ppu: ppu, baseR: 0.115, pawR: 0.105, extraR: outlinePx, color: outlineColor)

        // Torso expanded
        drawTorsoGeometry(in: ctx, proj: proj, pose: pose, ppu: ppu, extraR: outlinePx, fillColor: outlineColor)

        // Ears expanded
        drawEarGeometry(in: ctx, proj: proj, pose: pose, isLeft: true, ppu: ppu, extraR: outlinePx, fillColor: outlineColor, innerColor: nil)
        drawEarGeometry(in: ctx, proj: proj, pose: pose, isLeft: false, ppu: ppu, extraR: outlinePx, fillColor: outlineColor, innerColor: nil)

        // Head expanded
        drawHeadSphere(in: ctx, proj: proj, pose: pose, ppu: ppu, extraR: outlinePx, fillColor: outlineColor)

        ctx.restoreGState()
    }

    // MARK: - Depth-Sorted Body Pass

    private static func drawDepthSortedBody(
        in ctx: CGContext,
        proj: CatProjection,
        pose: CatPose,
        palette: CatPalette,
        ppu: Double
    ) {
        let pTailMid = proj.project(pose.tail[min(3, pose.tail.count - 1)]).depth
        let pFL = (proj.project(pose.flShoulder).depth + proj.project(pose.flPaw).depth) * 0.5
        let pFR = (proj.project(pose.frShoulder).depth + proj.project(pose.frPaw).depth) * 0.5
        let pBL = (proj.project(pose.blHip).depth + proj.project(pose.blPaw).depth) * 0.5
        let pBR = (proj.project(pose.brHip).depth + proj.project(pose.brPaw).depth) * 0.5
        let pTorso = proj.project(pose.spineMid).depth
        let pHead = proj.project(pose.head).depth
        let pLEar = proj.project(pose.headToLocal(pose.leftEarBase)).depth - 0.04
        let pREar = proj.project(pose.headToLocal(pose.rightEarBase)).depth - 0.04

        let parts: [DepthPart] = [
            DepthPart(depth: pTailMid, kind: .tail),
            DepthPart(depth: pFL, kind: .leg(isFront: true, isLeft: true)),
            DepthPart(depth: pFR, kind: .leg(isFront: true, isLeft: false)),
            DepthPart(depth: pBL, kind: .leg(isFront: false, isLeft: true)),
            DepthPart(depth: pBR, kind: .leg(isFront: false, isLeft: false)),
            DepthPart(depth: pTorso, kind: .torso),
            DepthPart(depth: pLEar, kind: .ear(isLeft: true)),
            DepthPart(depth: pREar, kind: .ear(isLeft: false)),
            DepthPart(depth: pHead + 0.02, kind: .head)
        ].sorted { $0.depth < $1.depth }

        for part in parts {
            switch part.kind {
            case .tail:
                drawTailStroke(in: ctx, proj: proj, pose: pose, ppu: ppu, extraRadius: 0, color: palette.coatFill)
                if let stripe = palette.stripeColor {
                    drawTailStripes(in: ctx, proj: proj, pose: pose, ppu: ppu, stripeColor: stripe)
                } else if pose.expression == .asleep || pose.expression == .sleepy {
                    // Subtle inner contour along curled sleeping tail (catcursor.space hero cat detail!)
                    drawTailCrease(in: ctx, proj: proj, pose: pose, ppu: ppu, color: palette.creaseHighlight)
                }
            case .leg(let isFront, let isLeft):
                let isFar = part.depth < pTorso - 0.04
                let legColor = isFar ? palette.limbBackShade : palette.coatFill
                let (root, mid, paw) = legJoints(pose: pose, isFront: isFront, isLeft: isLeft)
                drawLegGeometry(
                    in: ctx, proj: proj,
                    root: root, mid: mid, paw: paw,
                    ppu: ppu,
                    baseR: isFront ? 0.095 : 0.115,
                    pawR: 0.105,
                    extraR: 0,
                    color: legColor
                )
                // Optional white/cream mittens
                if let mitten = palette.pawMittenColor {
                    let pPaw = proj.project(paw)
                    let r = CGFloat(0.088 * pPaw.scale * ppu)
                    ctx.setFillColor(mitten)
                    ctx.fillEllipse(in: CGRect(x: pPaw.point.x - r, y: pPaw.point.y - r * 0.85, width: r * 2, height: r * 1.7))
                }
                // Subtle separation contour on near legs (gives black cat readable limbs just like frame 01:29!)
                if !isFar {
                    drawLegCrease(in: ctx, proj: proj, root: root, mid: mid, paw: paw, ppu: ppu, color: palette.creaseHighlight)
                }
            case .torso:
                drawTorsoGeometry(in: ctx, proj: proj, pose: pose, ppu: ppu, extraR: 0, fillColor: palette.coatFill)
                if let belly = palette.bellyAccent {
                    drawBellyPatch(in: ctx, proj: proj, pose: pose, ppu: ppu, color: belly)
                }
                if let stripe = palette.stripeColor {
                    drawBackStripes(in: ctx, proj: proj, pose: pose, ppu: ppu, stripeColor: stripe)
                }
            case .ear(let isLeft):
                drawEarGeometry(
                    in: ctx, proj: proj, pose: pose,
                    isLeft: isLeft, ppu: ppu, extraR: 0,
                    fillColor: palette.coatFill,
                    innerColor: palette.earInnerColor
                )
            case .head:
                drawHeadSphere(in: ctx, proj: proj, pose: pose, ppu: ppu, extraR: 0, fillColor: palette.coatFill)
                // Delicate jaw/cheek contour separating round head from torso on dark coats (skipped during deep 3D roll)
                if abs(pose.bodyPitch) < 0.45 && palette.eyeRingStyle {
                    drawHeadJawCrease(in: ctx, proj: proj, pose: pose, ppu: ppu, color: palette.creaseHighlight)
                }
                if let stripe = palette.stripeColor {
                    drawForeheadStripes(in: ctx, proj: proj, pose: pose, ppu: ppu, stripeColor: stripe)
                }
                if let belly = palette.bellyAccent {
                    drawMuzzleAccent(in: ctx, proj: proj, pose: pose, ppu: ppu, color: belly)
                }
                drawFace(in: ctx, proj: proj, pose: pose, palette: palette, ppu: ppu)
            }
        }
    }

    private static func legJoints(pose: CatPose, isFront: Bool, isLeft: Bool) -> (Vec3, Vec3, Vec3) {
        switch (isFront, isLeft) {
        case (true, true): return (pose.flShoulder, pose.flElbow, pose.flPaw)
        case (true, false): return (pose.frShoulder, pose.frElbow, pose.frPaw)
        case (false, true): return (pose.blHip, pose.blKnee, pose.blPaw)
        case (false, false): return (pose.brHip, pose.brKnee, pose.brPaw)
        }
    }

    // MARK: - Primitive Part Renderers

    private static func drawTailStroke(
        in ctx: CGContext,
        proj: CatProjection,
        pose: CatPose,
        ppu: Double,
        extraRadius: CGFloat,
        color: CGColor
    ) {
        guard pose.tail.count >= 2 else { return }
        ctx.saveGState()
        ctx.setStrokeColor(color)
        ctx.setLineCap(.round)
        ctx.setLineJoin(.round)

        let pts = pose.tail.map { proj.project($0) }
        for i in 0..<(pts.count - 1) {
            let u = Double(i) / Double(pts.count - 1)
            let radiusUnits = 0.068 * (1.0 - u * 0.36)
            let w = CGFloat(radiusUnits * 2.0 * pts[i].scale * ppu) + extraRadius * 2.0
            ctx.setLineWidth(w)
            ctx.beginPath()
            ctx.move(to: pts[i].point)
            ctx.addLine(to: pts[i + 1].point)
            ctx.strokePath()
        }
        ctx.restoreGState()
    }

    private static func drawTailStripes(in ctx: CGContext, proj: CatProjection, pose: CatPose, ppu: Double, stripeColor: CGColor) {
        guard pose.tail.count >= 7 else { return }
        ctx.saveGState()
        ctx.setStrokeColor(stripeColor)
        ctx.setLineCap(.round)
        let pts = pose.tail.map { proj.project($0) }
        for idx in [2, 4, 6] {
            let prev = pts[max(0, idx - 1)].point
            let curr = pts[idx]
            let next = pts[min(pts.count - 1, idx + 1)].point
            let tx = next.x - prev.x
            let ty = next.y - prev.y
            let len = max(1e-3, hypot(tx, ty))
            let nx = -ty / len
            let ny = tx / len
            let u = Double(idx) / Double(pts.count - 1)
            let halfW = CGFloat(0.055 * (1.0 - u * 0.30) * curr.scale * ppu)
            ctx.setLineWidth(max(1.4, CGFloat(0.038 * curr.scale * ppu)))
            ctx.beginPath()
            ctx.move(to: CGPoint(x: curr.point.x - nx * halfW, y: curr.point.y - ny * halfW))
            ctx.addLine(to: CGPoint(x: curr.point.x + nx * halfW, y: curr.point.y + ny * halfW))
            ctx.strokePath()
        }
        ctx.restoreGState()
    }

    private static func drawTailCrease(in ctx: CGContext, proj: CatProjection, pose: CatPose, ppu: Double, color: CGColor) {
        guard pose.tail.count >= 6 else { return }
        let pts = pose.tail.map { proj.project($0).point }
        ctx.saveGState()
        // Slightly crisper sculptural inner contour separating curled sleeping tail from black fur (`f5_sleep_06..10`!)
        let creaseAlpha = max(0.22, color.alpha * 1.6)
        ctx.setStrokeColor(color.copy(alpha: min(0.32, creaseAlpha)) ?? color)
        ctx.setLineWidth(max(1.1, CGFloat(ppu * 0.026)))
        ctx.setLineCap(.round)
        ctx.setLineJoin(.round)
        let liftY = CGFloat(ppu * 0.042)
        ctx.beginPath()
        ctx.move(to: CGPoint(x: pts[1].x, y: pts[1].y + liftY))
        for i in 2..<pts.count {
            ctx.addLine(to: CGPoint(x: pts[i].x, y: pts[i].y + liftY))
        }
        ctx.strokePath()
        ctx.restoreGState()
    }

    private static func drawHeadJawCrease(in ctx: CGContext, proj: CatProjection, pose: CatPose, ppu: Double, color: CGColor) {
        let pHead = proj.project(pose.head)
        let rx = CGFloat(0.325 * pHead.scale * ppu)
        let ry = CGFloat(0.285 * pHead.scale * ppu)
        ctx.saveGState()
        ctx.setStrokeColor(color)
        ctx.setLineWidth(max(1.0, CGFloat(ppu * 0.022)))
        ctx.setLineCap(.round)
        ctx.beginPath()
        ctx.addArc(
            center: pHead.point,
            radius: min(rx, ry),
            startAngle: -.pi * 0.78,
            endAngle: -.pi * 0.22,
            clockwise: false
        )
        ctx.strokePath()
        ctx.restoreGState()
    }

    private static func drawLegGeometry(
        in ctx: CGContext,
        proj: CatProjection,
        root: Vec3,
        mid: Vec3,
        paw: Vec3,
        ppu: Double,
        baseR: Double,
        pawR: Double,
        extraR: CGFloat,
        color: CGColor
    ) {
        let p0 = proj.project(root)
        let p1 = proj.project(mid)
        let p2 = proj.project(paw)

        ctx.saveGState()
        ctx.setStrokeColor(color)
        ctx.setFillColor(color)
        ctx.setLineCap(.round)
        ctx.setLineJoin(.round)

        ctx.setLineWidth(CGFloat(baseR * 2.0 * p0.scale * ppu) + extraR * 2)
        ctx.beginPath()
        ctx.move(to: p0.point)
        ctx.addLine(to: p1.point)
        ctx.strokePath()

        ctx.setLineWidth(CGFloat(((baseR + pawR) * 0.5) * 2.0 * p1.scale * ppu) + extraR * 2)
        ctx.beginPath()
        ctx.move(to: p1.point)
        ctx.addLine(to: p2.point)
        ctx.strokePath()

        let pr = CGFloat(pawR * p2.scale * ppu) + extraR
        ctx.fillEllipse(in: CGRect(x: p2.point.x - pr, y: p2.point.y - pr * 0.90, width: pr * 2, height: pr * 1.80))
        ctx.restoreGState()
    }

    private static func drawLegCrease(
        in ctx: CGContext,
        proj: CatProjection,
        root: Vec3,
        mid: Vec3,
        paw: Vec3,
        ppu: Double,
        color: CGColor
    ) {
        let p0 = proj.project(root).point
        let p1 = proj.project(mid).point
        let p2 = proj.project(paw).point
        ctx.saveGState()
        ctx.setStrokeColor(color)
        ctx.setLineWidth(max(1.0, CGFloat(ppu * 0.025)))
        ctx.setLineCap(.round)
        let offset = CGFloat(ppu * 0.055)
        ctx.beginPath()
        ctx.move(to: CGPoint(x: p0.x - offset * 0.4, y: p0.y))
        ctx.addQuadCurve(to: CGPoint(x: p2.x - offset * 0.5, y: p2.y + offset * 0.6), control: CGPoint(x: p1.x - offset * 0.55, y: p1.y))
        ctx.strokePath()
        ctx.restoreGState()
    }

    private static func drawTorsoGeometry(
        in ctx: CGContext,
        proj: CatProjection,
        pose: CatPose,
        ppu: Double,
        extraR: CGFloat,
        fillColor: CGColor
    ) {
        ctx.saveGState()
        ctx.setFillColor(fillColor)
        ctx.setStrokeColor(fillColor)
        ctx.setLineCap(.round)
        ctx.setLineJoin(.round)

        // Smoothly interpolated organic spine envelope (eliminates discrete sphere bumps)
        let samples: [(Vec3, Double)] = [
            (pose.pelvis, 0.242),
            (pose.pelvis.lerped(to: pose.spineMid, t: 0.5), 0.246),
            (pose.spineMid, 0.242),
            (pose.spineMid.lerped(to: pose.chest, t: 0.5), 0.234),
            (pose.chest, 0.224),
            (pose.chest.lerped(to: pose.neck, t: 0.55), 0.198),
            (pose.neck, 0.172)
        ]

        let projected = samples.map { (proj.project($0.0), $0.1) }
        for i in 0..<(projected.count - 1) {
            let a = projected[i]
            let b = projected[i + 1]
            let avgR = CGFloat(((a.1 + b.1) * 0.5) * ((a.0.scale + b.0.scale) * 0.5) * ppu) + extraR
            ctx.setLineWidth(avgR * 2.0)
            ctx.beginPath()
            ctx.move(to: a.0.point)
            ctx.addLine(to: b.0.point)
            ctx.strokePath()
        }
        ctx.restoreGState()
    }

    private static func drawBellyPatch(in ctx: CGContext, proj: CatProjection, pose: CatPose, ppu: Double, color: CGColor) {
        let forwardDot = proj.dirToWorld(Vec3(0, -0.1, 1)).dot(proj.viewDirection)
        guard forwardDot > 0.15 else { return }
        let pChest = proj.project(pose.chest + Vec3(0, -0.05, 0.14))
        let rx = CGFloat(0.12 * pChest.scale * ppu * min(1.0, forwardDot * 1.35))
        let ry = CGFloat(0.16 * pChest.scale * ppu)
        ctx.saveGState()
        ctx.setFillColor(color)
        ctx.fillEllipse(in: CGRect(x: pChest.point.x - rx, y: pChest.point.y - ry, width: rx * 2, height: ry * 2))
        ctx.restoreGState()
    }

    private static func drawBackStripes(in ctx: CGContext, proj: CatProjection, pose: CatPose, ppu: Double, stripeColor: CGColor) {
        ctx.saveGState()
        ctx.setStrokeColor(stripeColor)
        ctx.setLineCap(.round)
        ctx.setLineWidth(max(1.5, CGFloat(ppu * 0.052)))

        for t in [0.18, 0.48, 0.78] {
            let spinePt = pose.pelvis.lerped(to: pose.chest, t: t)
            let top = proj.project(spinePt + Vec3(0, 0.19, 0)).point
            let leftFlank = proj.project(spinePt + Vec3(0.18, 0.03, 0)).point
            let rightFlank = proj.project(spinePt + Vec3(-0.18, 0.03, 0)).point
            ctx.beginPath()
            ctx.move(to: leftFlank)
            ctx.addQuadCurve(to: rightFlank, control: top)
            ctx.strokePath()
        }
        ctx.restoreGState()
    }

    private static func drawEarGeometry(
        in ctx: CGContext,
        proj: CatProjection,
        pose: CatPose,
        isLeft: Bool,
        ppu: Double,
        extraR: CGFloat,
        fillColor: CGColor,
        innerColor: CGColor?
    ) {
        let sign = isLeft ? 1.0 : -1.0
        let baseCenter = isLeft ? pose.leftEarBase : pose.rightEarBase
        let tipLocal = isLeft ? pose.leftEarTip : pose.rightEarTip

        // Build a true 3D-volumetric triangular cat ear (4 base corners around X & Z so side profiles stay plump!)
        let basePoints: [CGPoint] = [
            proj.project(pose.headToLocal(baseCenter + Vec3(-sign * 0.15, -0.07, 0.06))).point,
            proj.project(pose.headToLocal(baseCenter + Vec3(sign * 0.13, -0.14, 0.05))).point,
            proj.project(pose.headToLocal(baseCenter + Vec3(sign * 0.11, -0.14, -0.11))).point,
            proj.project(pose.headToLocal(baseCenter + Vec3(-sign * 0.13, -0.07, -0.10))).point
        ]
        let pTip = proj.project(pose.headToLocal(tipLocal)).point

        // Pick the two outermost base vertices perpendicular to tip->center for a clean silhouette from ANY 360° angle
        let baseMid = CGPoint(
            x: basePoints.reduce(0) { $0 + $1.x } / CGFloat(basePoints.count),
            y: basePoints.reduce(0) { $0 + $1.y } / CGFloat(basePoints.count)
        )
        let axisX = pTip.x - baseMid.x
        let axisY = pTip.y - baseMid.y
        let axisLen = max(1e-3, hypot(axisX, axisY))
        let perpX = -axisY / axisLen
        let perpY = axisX / axisLen

        var minProj = CGFloat.greatestFiniteMagnitude
        var maxProj = -CGFloat.greatestFiniteMagnitude
        var pLeft = basePoints[0]
        var pRight = basePoints[1]
        for bp in basePoints {
            let projVal = (bp.x - baseMid.x) * perpX + (bp.y - baseMid.y) * perpY
            if projVal < minProj { minProj = projVal; pLeft = bp }
            if projVal > maxProj { maxProj = projVal; pRight = bp }
        }

        let path = CGMutablePath()
        path.move(to: pLeft)
        path.addLine(to: pTip)
        path.addLine(to: pRight)
        path.closeSubpath()

        ctx.saveGState()
        ctx.setFillColor(fillColor)
        ctx.setStrokeColor(fillColor)
        ctx.setLineJoin(.round)
        ctx.setLineCap(.round)
        // Soft rounded ear tips via stroked contour
        let tipRounding = CGFloat(ppu * 0.062) + extraR * 2.0
        ctx.setLineWidth(tipRounding)
        ctx.addPath(path)
        ctx.drawPath(using: .fillStroke)

        // Subtle inner ear blush when facing viewer
        if let inner = innerColor, extraR == 0 {
            let faceVis = proj.dirToWorld(pose.headDirToLocal(Vec3(0, 0, 1))).dot(proj.viewDirection)
            if faceVis > 0.18 {
                let cIn = CGPoint(x: pLeft.x * 0.62 + pTip.x * 0.24 + pRight.x * 0.14, y: pLeft.y * 0.62 + pTip.y * 0.24 + pRight.y * 0.14)
                let cOut = CGPoint(x: pRight.x * 0.62 + pTip.x * 0.24 + pLeft.x * 0.14, y: pRight.y * 0.62 + pTip.y * 0.24 + pLeft.y * 0.14)
                let cTip = CGPoint(x: pTip.x * 0.70 + (pLeft.x + pRight.x) * 0.15, y: pTip.y * 0.70 + (pLeft.y + pRight.y) * 0.15)
                ctx.setFillColor(inner)
                ctx.beginPath()
                ctx.move(to: cIn)
                ctx.addLine(to: cTip)
                ctx.addLine(to: cOut)
                ctx.closePath()
                ctx.fillPath()
            }
        }
        ctx.restoreGState()
    }

    private static func drawHeadSphere(
        in ctx: CGContext,
        proj: CatProjection,
        pose: CatPose,
        ppu: Double,
        extraR: CGFloat,
        fillColor: CGColor
    ) {
        let pHead = proj.project(pose.head)
        let rx = CGFloat(0.345 * pHead.scale * ppu) + extraR
        let ry = CGFloat(0.305 * pHead.scale * ppu) + extraR

        ctx.saveGState()
        ctx.setFillColor(fillColor)
        ctx.fillEllipse(in: CGRect(x: pHead.point.x - rx, y: pHead.point.y - ry, width: rx * 2, height: ry * 2))
        ctx.restoreGState()
    }

    private static func drawForeheadStripes(in ctx: CGContext, proj: CatProjection, pose: CatPose, ppu: Double, stripeColor: CGColor) {
        let faceDot = proj.dirToWorld(pose.headDirToLocal(Vec3(0, 0.25, 0.96))).dot(proj.viewDirection)
        guard faceDot > 0.05 else { return }

        ctx.saveGState()
        ctx.setStrokeColor(stripeColor)
        ctx.setLineCap(.round)
        ctx.setLineWidth(max(1.2, CGFloat(ppu * 0.036)))

        for dx in [-0.075, 0.0, 0.075] {
            let a = proj.project(pose.headToLocal(Vec3(dx, 0.25, 0.19))).point
            let b = proj.project(pose.headToLocal(Vec3(dx * 0.85, 0.12, 0.29))).point
            ctx.beginPath()
            ctx.move(to: a)
            ctx.addLine(to: b)
            ctx.strokePath()
        }
        ctx.restoreGState()
    }

    private static func drawMuzzleAccent(in ctx: CGContext, proj: CatProjection, pose: CatPose, ppu: Double, color: CGColor) {
        let faceDot = proj.dirToWorld(pose.headDirToLocal(Vec3(0, -0.1, 1))).dot(proj.viewDirection)
        guard faceDot > 0.20 else { return }
        let pMuzzle = proj.project(pose.headToLocal(Vec3(0, -0.145, 0.295)))
        let rx = CGFloat(0.098 * pMuzzle.scale * ppu * min(1.0, faceDot * 1.25))
        let ry = CGFloat(0.062 * pMuzzle.scale * ppu)
        ctx.saveGState()
        ctx.setFillColor(color)
        ctx.fillEllipse(in: CGRect(x: pMuzzle.point.x - rx, y: pMuzzle.point.y - ry, width: rx * 2, height: ry * 2))
        ctx.restoreGState()
    }

    // MARK: - Expressive Eyes, Mouth & Loading Forehead Spinner

    private static func drawFace(
        in ctx: CGContext,
        proj: CatProjection,
        pose: CatPose,
        palette: CatPalette,
        ppu: Double
    ) {
        let viewDir = proj.viewDirection

        // Left & right eye 3D anchors on front-lower head surface
        let eyeSpecs: [(pos: Vec3, normal: Vec3)] = [
            (Vec3(0.125, -0.02, 0.295), Vec3(0.36, -0.05, 0.93)),
            (Vec3(-0.125, -0.02, 0.295), Vec3(-0.36, -0.05, 0.93))
        ]

        for spec in eyeSpecs {
            let worldNormal = proj.dirToWorld(pose.headDirToLocal(spec.normal))
            let vis = worldNormal.dot(viewDir)
            guard vis > 0.06 else { continue }

            let pEye = proj.project(pose.headToLocal(spec.pos))
            let foreshorten = max(0.34, min(1.0, vis * 1.15))
            let rx = CGFloat(0.072 * pEye.scale * ppu * foreshorten)
            let ry = CGFloat(0.082 * pEye.scale * ppu)
            let strokeW = max(1.3, CGFloat(0.023 * pEye.scale * ppu))

            ctx.saveGState()
            switch pose.expression {
            case .happy, .meow:
                // Joyful upward curved arcs `^ ^`
                ctx.setStrokeColor(palette.happyArcColor)
                ctx.setLineWidth(strokeW * 1.15)
                ctx.setLineCap(.round)
                ctx.beginPath()
                ctx.move(to: CGPoint(x: pEye.point.x - rx * 1.05, y: pEye.point.y - ry * 0.15))
                ctx.addQuadCurve(
                    to: CGPoint(x: pEye.point.x + rx * 1.05, y: pEye.point.y - ry * 0.15),
                    control: CGPoint(x: pEye.point.x, y: pEye.point.y + ry * 0.95)
                )
                ctx.strokePath()

            case .asleep:
                // Peaceful warm downward curved golden crescents `u u` (`f5_sleep_06..10`)
                ctx.setStrokeColor(palette.happyArcColor)
                ctx.setLineWidth(strokeW * 1.08)
                ctx.setLineCap(.round)
                ctx.beginPath()
                ctx.move(to: CGPoint(x: pEye.point.x - rx * 1.02, y: pEye.point.y + ry * 0.14))
                ctx.addQuadCurve(
                    to: CGPoint(x: pEye.point.x + rx * 1.02, y: pEye.point.y + ry * 0.14),
                    control: CGPoint(x: pEye.point.x, y: pEye.point.y - ry * 0.85)
                )
                ctx.strokePath()

            case .dizzy:
                // Dizzy squinted X / arc
                ctx.setStrokeColor(palette.happyArcColor)
                ctx.setLineWidth(strokeW)
                ctx.setLineCap(.round)
                ctx.beginPath()
                ctx.move(to: CGPoint(x: pEye.point.x - rx * 0.75, y: pEye.point.y - ry * 0.5))
                ctx.addLine(to: CGPoint(x: pEye.point.x + rx * 0.75, y: pEye.point.y + ry * 0.5))
                ctx.move(to: CGPoint(x: pEye.point.x + rx * 0.75, y: pEye.point.y - ry * 0.5))
                ctx.addLine(to: CGPoint(x: pEye.point.x - rx * 0.75, y: pEye.point.y + ry * 0.5))
                ctx.strokePath()

            case .blink:
                // Soft gentle curved blink matching `a_lclick2_p08` & `a_hold_u02`
                ctx.setStrokeColor(palette.happyArcColor)
                ctx.setLineWidth(strokeW)
                ctx.setLineCap(.round)
                ctx.beginPath()
                ctx.move(to: CGPoint(x: pEye.point.x - rx * 0.96, y: pEye.point.y + ry * 0.05))
                ctx.addQuadCurve(
                    to: CGPoint(x: pEye.point.x + rx * 0.96, y: pEye.point.y + ry * 0.05),
                    control: CGPoint(x: pEye.point.x, y: pEye.point.y - ry * 0.42)
                )
                ctx.strokePath()

            case .sleepy:
                // Heavy flat-topped drowsy half-lids (`sheet_B` col 10 & `f5_sleep_04_3000ms`!)
                let topY = pEye.point.y + ry * 0.08
                let botY = pEye.point.y - ry * 0.82
                if palette.eyeRingStyle {
                    ctx.setFillColor(palette.coatFill)
                    ctx.setStrokeColor(palette.eyePrimary)
                    ctx.setLineWidth(strokeW)
                    ctx.setLineJoin(.round)
                    ctx.setLineCap(.round)
                    ctx.beginPath()
                    ctx.move(to: CGPoint(x: pEye.point.x - rx * 1.02, y: topY))
                    ctx.addLine(to: CGPoint(x: pEye.point.x + rx * 1.02, y: topY))
                    ctx.addQuadCurve(
                        to: CGPoint(x: pEye.point.x - rx * 1.02, y: topY),
                        control: CGPoint(x: pEye.point.x, y: botY - ry * 0.48)
                    )
                    ctx.closePath()
                    ctx.drawPath(using: .fillStroke)
                } else {
                    let eyeRect = CGRect(x: pEye.point.x - rx, y: botY, width: rx * 2, height: topY - botY)
                    ctx.setFillColor(palette.eyePrimary)
                    ctx.fillEllipse(in: eyeRect)
                    ctx.setStrokeColor(palette.eyeRim)
                    ctx.setLineWidth(max(1.0, strokeW * 0.65))
                    ctx.strokeEllipse(in: eyeRect)
                }

            case .neutral, .loading:
                let openFactor = max(0.15, 1.0 - pose.blinkAmount * 0.85)
                let curRy = ry * CGFloat(openFactor)
                let eyeRect = CGRect(x: pEye.point.x - rx, y: pEye.point.y - curRy, width: rx * 2, height: curRy * 2)
                if palette.eyeRingStyle {
                    // Iconic hollow amber ring eye!
                    ctx.setFillColor(palette.coatFill)
                    ctx.fillEllipse(in: eyeRect)
                    ctx.setStrokeColor(palette.eyePrimary)
                    ctx.setLineWidth(strokeW)
                    ctx.strokeEllipse(in: eyeRect)
                } else {
                    // Orange/light cat crisp white-rimmed dark expressive eye
                    ctx.setFillColor(palette.eyePrimary)
                    ctx.fillEllipse(in: eyeRect)
                    ctx.setStrokeColor(palette.eyeRim)
                    ctx.setLineWidth(max(1.1, strokeW * 0.72))
                    ctx.strokeEllipse(in: eyeRect)
                    // Specular highlight dot
                    let sr = min(rx, curRy) * 0.34
                    ctx.setFillColor(CGColor(srgbRed: 1, green: 1, blue: 1, alpha: 0.92))
                    ctx.fillEllipse(in: CGRect(x: pEye.point.x - sr * 1.1, y: pEye.point.y + sr * 0.25, width: sr * 1.1, height: sr * 1.1))
                }
            }
            ctx.restoreGState()
        }

        // Open pink mouth during Meow
        let mouthVis = proj.dirToWorld(pose.headDirToLocal(Vec3(0, -0.15, 0.98))).dot(viewDir)
        if pose.mouthOpen > 0.12 && mouthVis > 0.12 {
            let pMouth = proj.project(pose.headToLocal(Vec3(0, -0.115, 0.315)))
            let mw = CGFloat(0.068 * pMouth.scale * ppu * min(1.0, mouthVis * 1.2))
            let mh = CGFloat(0.075 * pMouth.scale * ppu * pose.mouthOpen)
            ctx.saveGState()
            // Deep rose mouth cavity
            ctx.setFillColor(CGColor(srgbRed: 0.89, green: 0.31, blue: 0.38, alpha: 1.0))
            let mRect = CGRect(x: pMouth.point.x - mw, y: pMouth.point.y - mh, width: mw * 2, height: mh * 1.65)
            ctx.fillEllipse(in: mRect)
            // Soft pink tongue at bottom
            ctx.setFillColor(CGColor(srgbRed: 0.98, green: 0.62, blue: 0.66, alpha: 1.0))
            ctx.fillEllipse(in: CGRect(x: pMouth.point.x - mw * 0.62, y: pMouth.point.y - mh * 0.92, width: mw * 1.24, height: mh * 0.72))
            // Tiny crisp white upper fang accent
            ctx.setFillColor(CGColor(srgbRed: 1, green: 1, blue: 1, alpha: 0.95))
            let fr = max(1.0, mw * 0.22)
            ctx.fillEllipse(in: CGRect(x: pMouth.point.x - mw * 0.55, y: pMouth.point.y + mh * 0.25, width: fr, height: fr * 1.2))
            ctx.fillEllipse(in: CGRect(x: pMouth.point.x + mw * 0.32, y: pMouth.point.y + mh * 0.25, width: fr, height: fr * 1.2))
            ctx.restoreGState()
        }

        // Forehead circular loading dot spinner (frame 00:20!)
        if pose.fx.loadingAlpha > 0.05 {
            let foreheadVis = proj.dirToWorld(pose.headDirToLocal(Vec3(0, 0.20, 0.97))).dot(viewDir)
            if foreheadVis > 0.08 {
                let pF = proj.project(pose.headToLocal(Vec3(0, 0.145, 0.305)))
                let ringR = CGFloat(0.072 * pF.scale * ppu)
                let dotCount = 8
                ctx.saveGState()
                for i in 0..<dotCount {
                    let frac = Double(i) / Double(dotCount)
                    let angle = -frac * .pi * 2.0 - pose.fx.loadingPhase * .pi * 2.0
                    let dx = cos(angle) * Double(ringR)
                    let dy = sin(angle) * Double(ringR)
                    let lead = (1.0 - frac)
                    let dotR = max(0.8, CGFloat(0.015 * pF.scale * ppu * (0.55 + 0.55 * lead)))
                    let lum: CGFloat = palette.eyeRingStyle ? 0.95 : 0.15
                    ctx.setFillColor(CGColor(srgbRed: lum, green: lum, blue: lum, alpha: (0.22 + 0.78 * lead) * pose.fx.loadingAlpha))
                    ctx.fillEllipse(in: CGRect(x: pF.point.x + CGFloat(dx) - dotR, y: pF.point.y + CGFloat(dy) - dotR, width: dotR * 2, height: dotR * 2))
                }
                ctx.restoreGState()
            }
        }
    }

    // MARK: - Comic & Atmospheric FX

    private static func drawFX(
        in ctx: CGContext,
        proj: CatProjection,
        pose: CatPose,
        palette: CatPalette,
        ppu: Double
    ) {
        let fx = pose.fx

        // 1. MEOW! comic speech bubble (frames 00:24, 00:42, 00:44)
        if fx.meowBubbleAlpha > 0.02 {
            drawMeowBubble(in: ctx, proj: proj, pose: pose, ppu: ppu, alpha: fx.meowBubbleAlpha, scale: fx.meowBubbleScale)
        }

        // 2. Purr vibration arcs `((  ))` + rising golden hearts (frames 00:46, 00:50, 01:24)
        if fx.purrIntensity > 0.02 {
            drawPurrFX(in: ctx, proj: proj, pose: pose, ppu: ppu, intensity: fx.purrIntensity, phase: fx.purrPhase)
        }

        // 3. Dizzy orbiting golden stars (frames 00:17, 01:18)
        if fx.dizzyIntensity > 0.02 {
            drawDizzyStars(in: ctx, proj: proj, pose: pose, ppu: ppu, intensity: fx.dizzyIntensity, phase: fx.dizzyPhase)
        }

        // 4. Floating Zzz during Sleep (frame 00:52)
        if fx.sleepZAlpha > 0.02 {
            drawSleepZzz(in: ctx, proj: proj, pose: pose, ppu: ppu, alpha: fx.sleepZAlpha, phase: fx.sleepZPhase)
        }

        // 5. Paw swat impact ticks
        if fx.swatIntensity > 0.04 {
            drawSwatSparks(in: ctx, proj: proj, pose: pose, ppu: ppu, intensity: fx.swatIntensity, side: fx.swatSide)
        }
    }

    private static func drawMeowBubble(
        in ctx: CGContext,
        proj: CatProjection,
        pose: CatPose,
        ppu: Double,
        alpha: Double,
        scale: Double
    ) {
        let pHead = proj.project(pose.head).point
        let bubbleCenter = CGPoint(x: pHead.x - CGFloat(ppu * 0.28), y: pHead.y + CGFloat(ppu * 0.96))
        let bw = CGFloat(ppu * 1.18 * scale)
        let bh = CGFloat(ppu * 0.50 * scale)

        ctx.saveGState()
        ctx.setAlpha(CGFloat(alpha))

        let ink = CGColor(srgbRed: 0.06, green: 0.06, blue: 0.06, alpha: 1.0)
        let white = CGColor(srgbRed: 0.99, green: 0.99, blue: 0.98, alpha: 1.0)
        let strokeW = max(1.4, CGFloat(ppu * 0.038))

        // Two trailing thought/speech bubbles leading toward the cat's head
        let dot1 = CGPoint(x: bubbleCenter.x + bw * 0.16, y: bubbleCenter.y - bh * 0.68)
        let dot2 = CGPoint(x: bubbleCenter.x + bw * 0.24, y: bubbleCenter.y - bh * 0.94)
        let r1 = CGFloat(ppu * 0.062 * scale)
        let r2 = CGFloat(ppu * 0.038 * scale)

        ctx.setFillColor(white)
        ctx.setStrokeColor(ink)
        ctx.setLineWidth(strokeW)

        for (pt, r) in [(dot2, r2), (dot1, r1)] {
            let rect = CGRect(x: pt.x - r, y: pt.y - r, width: r * 2, height: r * 2)
            ctx.fillEllipse(in: rect)
            ctx.strokeEllipse(in: rect)
        }

        // Main oval speech bubble
        let ovalRect = CGRect(x: bubbleCenter.x - bw * 0.5, y: bubbleCenter.y - bh * 0.5, width: bw, height: bh)
        ctx.fillEllipse(in: ovalRect)
        ctx.strokeEllipse(in: ovalRect)

        // Crisp bold "MEOW!" lettering via CoreText
        let fontSize = max(7.0, CGFloat(ppu * 0.255 * scale))
        let font = CTFontCreateWithName("AvenirNext-Heavy" as CFString, fontSize, nil)
        let attrs: [NSAttributedString.Key: Any] = [
            NSAttributedString.Key(kCTFontAttributeName as String): font,
            NSAttributedString.Key(kCTForegroundColorAttributeName as String): ink
        ]
        let attrStr = NSAttributedString(string: "MEOW!", attributes: attrs)
        let line = CTLineCreateWithAttributedString(attrStr)
        var ascent: CGFloat = 0
        var descent: CGFloat = 0
        let width = CGFloat(CTLineGetTypographicBounds(line, &ascent, &descent, nil))
        ctx.textMatrix = .identity
        ctx.textPosition = CGPoint(
            x: bubbleCenter.x - width * 0.5,
            y: bubbleCenter.y - (ascent - descent) * 0.42
        )
        CTLineDraw(line, ctx)

        ctx.restoreGState()
    }

    private static func drawPurrFX(
        in ctx: CGContext,
        proj: CatProjection,
        pose: CatPose,
        ppu: Double,
        intensity: Double,
        phase: Double
    ) {
        let pBody = proj.project(pose.spineMid + Vec3(0, 0.25, 0)).point
        let pTop = proj.project(pose.head + Vec3(0, 0.42, 0)).point

        ctx.saveGState()
        // Dual curved vibration arcs `((  ))` flanking body
        let pulse = 0.72 + 0.28 * sin(phase * .pi * 10)
        ctx.setStrokeColor(CGColor(srgbRed: 0.30, green: 0.30, blue: 0.28, alpha: intensity * pulse * 0.85))
        ctx.setLineWidth(max(1.5, CGFloat(ppu * 0.032)))
        ctx.setLineCap(.round)

        for side in [-1.0, 1.0] {
            for ring in 0..<2 {
                let rad = CGFloat(ppu * (0.62 + Double(ring) * 0.14))
                let arcSpan: CGFloat = 0.42
                let baseAngle: CGFloat = side > 0 ? 0.0 : .pi
                ctx.beginPath()
                ctx.addArc(
                    center: pBody,
                    radius: rad,
                    startAngle: baseAngle - arcSpan,
                    endAngle: baseAngle + arcSpan,
                    clockwise: false
                )
                ctx.strokePath()
            }
        }

        // Rising golden hearts (pure Bezier vector, zero emojis)
        let amber = CGColor(srgbRed: 0.914, green: 0.710, blue: 0.227, alpha: 1.0)
        let heartConfigs: [(offset: Double, xBias: Double, size: Double)] = [
            (0.00, -0.48, 0.15),
            (0.35,  0.46, 0.17),
            (0.68, -0.18, 0.13)
        ]
        for cfg in heartConfigs {
            let u = (phase * 1.4 + cfg.offset).truncatingRemainder(dividingBy: 1.0)
            let fade = sin(u * .pi) * intensity
            guard fade > 0.05 else { continue }
            let hx = pTop.x + CGFloat((cfg.xBias + sin(u * .pi * 2) * 0.10) * ppu)
            let hy = pTop.y + CGFloat((0.10 + u * 0.68) * ppu)
            let hs = CGFloat(cfg.size * ppu * (0.75 + 0.35 * sin(u * .pi)))
            drawHeart(in: ctx, center: CGPoint(x: hx, y: hy), size: hs, color: amber, alpha: fade)
        }

        ctx.restoreGState()
    }

    private static func drawHeart(in ctx: CGContext, center: CGPoint, size s: CGFloat, color: CGColor, alpha: Double) {
        ctx.saveGState()
        ctx.setAlpha(CGFloat(alpha))
        ctx.setFillColor(color)
        ctx.translateBy(x: center.x, y: center.y)
        let path = CGMutablePath()
        path.move(to: CGPoint(x: 0, y: -s * 0.75))
        path.addCurve(
            to: CGPoint(x: -s, y: s * 0.20),
            control1: CGPoint(x: -s * 0.95, y: -s * 0.28),
            control2: CGPoint(x: -s * 1.10, y: -s * 0.05)
        )
        path.addCurve(
            to: CGPoint(x: 0, y: s * 0.42),
            control1: CGPoint(x: -s * 0.85, y: s * 0.85),
            control2: CGPoint(x: -s * 0.15, y: s * 0.78)
        )
        path.addCurve(
            to: CGPoint(x: s, y: s * 0.20),
            control1: CGPoint(x: s * 0.15, y: s * 0.78),
            control2: CGPoint(x: s * 0.85, y: s * 0.85)
        )
        path.addCurve(
            to: CGPoint(x: 0, y: -s * 0.75),
            control1: CGPoint(x: s * 1.10, y: -s * 0.05),
            control2: CGPoint(x: s * 0.95, y: -s * 0.28)
        )
        path.closeSubpath()
        ctx.addPath(path)
        ctx.fillPath()
        ctx.restoreGState()
    }

    private static func drawDizzyStars(
        in ctx: CGContext,
        proj: CatProjection,
        pose: CatPose,
        ppu: Double,
        intensity: Double,
        phase: Double
    ) {
        let pCenter = proj.project(Vec3(0, 0.82, 0.05)).point
        let rx = CGFloat(ppu * 0.56)
        let ry = CGFloat(ppu * 0.18)
        let amber = CGColor(srgbRed: 0.94, green: 0.74, blue: 0.20, alpha: 1.0)

        ctx.saveGState()
        for i in 0..<4 {
            let angle = phase * .pi * 2.0 + Double(i) * (.pi / 2.0)
            let sx = pCenter.x + CGFloat(cos(angle)) * rx
            let sy = pCenter.y + CGFloat(sin(angle)) * ry
            let r = CGFloat(ppu * (0.095 + 0.03 * sin(angle)))
            drawSparkleStar(in: ctx, center: CGPoint(x: sx, y: sy), radius: r, color: amber, alpha: intensity)
        }
        ctx.restoreGState()
    }

    private static func drawSparkleStar(in ctx: CGContext, center: CGPoint, radius r: CGFloat, color: CGColor, alpha: Double) {
        ctx.saveGState()
        ctx.setAlpha(CGFloat(alpha))
        ctx.setFillColor(color)
        let inner = r * 0.34
        let path = CGMutablePath()
        for i in 0..<8 {
            let ang = CGFloat(i) * .pi / 4.0
            let dist = (i % 2 == 0) ? r : inner
            let pt = CGPoint(x: center.x + cos(ang) * dist, y: center.y + sin(ang) * dist)
            if i == 0 { path.move(to: pt) } else { path.addLine(to: pt) }
        }
        path.closeSubpath()
        ctx.addPath(path)
        ctx.fillPath()
        ctx.restoreGState()
    }

    private static func drawSleepZzz(
        in ctx: CGContext,
        proj: CatProjection,
        pose: CatPose,
        ppu: Double,
        alpha: Double,
        phase: Double
    ) {
        // Anchor directly above the sleeping neck/upper-back dome (`f5_sleep_06..10`!)
        let pNeck = proj.project(pose.neck).point
        let pBack = proj.project(pose.spineMid).point
        let origin = CGPoint(x: pNeck.x * 0.55 + pBack.x * 0.45, y: max(pNeck.y, pBack.y))

        ctx.saveGState()
        ctx.setLineCap(.round)
        ctx.setLineJoin(.round)

        // 3 staggered slanted Zs rising diagonally up-right, dark crisp small -> large fading light gray!
        for i in 0..<3 {
            let u = (phase + Double(i) * 0.333).truncatingRemainder(dividingBy: 1.0)
            let fadeIn = min(1.0, u / 0.16)
            let fadeOut = 1.0 - max(0.0, (u - 0.62) / 0.38)
            let fade = fadeIn * fadeOut * alpha
            guard fade > 0.04 else { continue }

            let zx = origin.x + CGFloat((0.18 + u * 0.34 + sin(u * .pi * 2.0) * 0.025) * ppu)
            let zy = origin.y + CGFloat((0.34 + u * 0.66) * ppu)
            let sz = CGFloat((0.075 + u * 0.115) * ppu)
            let skew = sz * 0.14
            // Progressively lighter gray as Z rises (`f5_sleep_07..10`)
            let gray = CGFloat(0.22 + u * 0.46)

            ctx.saveGState()
            ctx.setStrokeColor(CGColor(srgbRed: gray, green: gray, blue: gray, alpha: fade * 0.92))
            ctx.setLineWidth(max(1.3, sz * 0.24))
            ctx.beginPath()
            ctx.move(to: CGPoint(x: zx - sz * 0.48 + skew, y: zy + sz * 0.54))
            ctx.addLine(to: CGPoint(x: zx + sz * 0.50 + skew, y: zy + sz * 0.54))
            ctx.addLine(to: CGPoint(x: zx - sz * 0.50 - skew, y: zy - sz * 0.54))
            ctx.addLine(to: CGPoint(x: zx + sz * 0.48 - skew, y: zy - sz * 0.54))
            ctx.strokePath()
            ctx.restoreGState()
        }
        ctx.restoreGState()
    }

    private static func drawSwatSparks(
        in ctx: CGContext,
        proj: CatProjection,
        pose: CatPose,
        ppu: Double,
        intensity: Double,
        side: Int
    ) {
        // Crisp comic black-with-white-halo radial impact bursts around the paw strike dot (`sheet_D1.png`!)
        let center3D: Vec3
        let rayCount: Int
        let spreadStart: Double
        let spreadEnd: Double
        if side == -1 {
            center3D = Vec3(pose.flPaw.x, 0.03, pose.flPaw.z + 0.03)
            rayCount = 4
            spreadStart = -1.25
            spreadEnd = 1.25
        } else if side == 1 {
            center3D = Vec3(pose.frPaw.x, 0.03, pose.frPaw.z + 0.03)
            rayCount = 4
            spreadStart = -1.25
            spreadEnd = 1.25
        } else {
            center3D = Vec3(0, 0.03, (pose.flPaw.z + pose.frPaw.z) * 0.5 + 0.04)
            rayCount = 5
            spreadStart = -1.55
            spreadEnd = 1.55
        }

        let coreW = max(1.6, CGFloat(ppu * 0.036))
        let haloW = coreW + max(1.6, CGFloat(ppu * 0.032))

        var segments: [(CGPoint, CGPoint)] = []
        segments.reserveCapacity(rayCount)
        for i in 0..<rayCount {
            let frac = Double(i) / Double(max(1, rayCount - 1))
            let a = spreadStart + frac * (spreadEnd - spreadStart)
            let dirX = sin(a)
            let dirZ = cos(a)
            let r0 = 0.14 + (1.0 - intensity) * 0.06
            let r1 = r0 + 0.12 + intensity * 0.08
            let p0 = proj.project(center3D + Vec3(dirX * r0, 0, dirZ * r0)).point
            let p1 = proj.project(center3D + Vec3(dirX * r1, 0, dirZ * r1)).point
            segments.append((p0, p1))
        }

        ctx.saveGState()
        ctx.setLineCap(.round)

        // Pass 1: Crisp white sticker halo
        ctx.setStrokeColor(CGColor(srgbRed: 0.99, green: 0.99, blue: 0.98, alpha: intensity * 0.92))
        ctx.setLineWidth(haloW)
        for (p0, p1) in segments {
            ctx.beginPath()
            ctx.move(to: p0)
            ctx.addLine(to: p1)
            ctx.strokePath()
        }

        // Pass 2: Bold dark comic ink core
        ctx.setStrokeColor(CGColor(srgbRed: 0.06, green: 0.06, blue: 0.06, alpha: intensity * 0.94))
        ctx.setLineWidth(coreW)
        for (p0, p1) in segments {
            ctx.beginPath()
            ctx.move(to: p0)
            ctx.addLine(to: p1)
            ctx.strokePath()
        }
        ctx.restoreGState()
    }

    // MARK: - Colorful 3D Skeleton Rig Overlay (`Show bones` — frames 00:46, 00:48, 00:50)

    private static func drawBonesOverlay(in ctx: CGContext, proj: CatProjection, pose: CatPose, ppu: Double) {
        ctx.saveGState()
        ctx.setLineCap(.round)
        ctx.setLineJoin(.round)
        let lineW = max(1.4, CGFloat(ppu * 0.024))
        let dotR = max(2.2, CGFloat(ppu * 0.036))

        let mint = CGColor(srgbRed: 0.43, green: 0.91, blue: 0.66, alpha: 0.95)
        let amber = CGColor(srgbRed: 0.96, green: 0.67, blue: 0.18, alpha: 0.95)
        let cyan = CGColor(srgbRed: 0.34, green: 0.80, blue: 0.95, alpha: 0.95)
        let lavender = CGColor(srgbRed: 0.72, green: 0.58, blue: 1.00, alpha: 0.95)
        let pink = CGColor(srgbRed: 1.00, green: 0.42, blue: 0.55, alpha: 0.95)
        let teal = CGColor(srgbRed: 0.31, green: 0.82, blue: 0.77, alpha: 0.95)
        let coral = CGColor(srgbRed: 0.96, green: 0.53, blue: 0.42, alpha: 0.95)
        let sky = CGColor(srgbRed: 0.39, green: 0.70, blue: 0.93, alpha: 0.95)

        var allJoints: [CGPoint] = []

        func drawChain(_ points3D: [Vec3], color: CGColor) {
            let pts = points3D.map { proj.project($0).point }
            allJoints.append(contentsOf: pts)
            ctx.setStrokeColor(color)
            ctx.setLineWidth(lineW)
            ctx.beginPath()
            for (i, pt) in pts.enumerated() {
                if i == 0 { ctx.move(to: pt) } else { ctx.addLine(to: pt) }
            }
            ctx.strokePath()
        }

        // Tail chain (lavender)
        drawChain(pose.tail, color: lavender)

        // Spine chain (cyan & amber)
        drawChain([pose.pelvis, pose.spineMid], color: cyan)
        drawChain([pose.spineMid, pose.chest, pose.neck], color: amber)

        // Head & Ears (mint)
        let lEar = pose.headToLocal(pose.leftEarTip)
        let rEar = pose.headToLocal(pose.rightEarTip)
        let nose = pose.headToLocal(Vec3(0, -0.05, 0.31))
        drawChain([pose.neck, pose.head, lEar], color: mint)
        drawChain([pose.head, rEar], color: mint)
        drawChain([pose.head, nose], color: mint)

        // 4 Legs (distinct color-coded chains)
        drawChain([pose.chest, pose.flShoulder, pose.flElbow, pose.flPaw], color: pink)
        drawChain([pose.chest, pose.frShoulder, pose.frElbow, pose.frPaw], color: teal)
        drawChain([pose.pelvis, pose.blHip, pose.blKnee, pose.blPaw], color: coral)
        drawChain([pose.pelvis, pose.brHip, pose.brKnee, pose.brPaw], color: sky)

        // Crisp white-filled joint nodes with thin ink border
        for pt in allJoints {
            let r = CGRect(x: pt.x - dotR, y: pt.y - dotR, width: dotR * 2, height: dotR * 2)
            ctx.setFillColor(CGColor(srgbRed: 1, green: 1, blue: 1, alpha: 0.98))
            ctx.fillEllipse(in: r)
            ctx.setStrokeColor(CGColor(srgbRed: 0.05, green: 0.05, blue: 0.06, alpha: 0.85))
            ctx.setLineWidth(max(0.8, dotR * 0.28))
            ctx.strokeEllipse(in: r)
        }
        ctx.restoreGState()
    }
}
