import Foundation
import CoreGraphics

/// Complete 3D articulated cat skeleton pose in local space (Y-up, +Z forward, +X cat's left).
public struct CatPose: Sendable {
    // Spine & Head
    public var pelvis: Vec3
    public var spineMid: Vec3
    public var chest: Vec3
    public var neck: Vec3
    public var head: Vec3
    public var headPitch: Double
    public var headRoll: Double
    public var headYaw: Double

    // Ears (base and tip in local space, transformed with head)
    public var leftEarBase: Vec3
    public var leftEarTip: Vec3
    public var rightEarBase: Vec3
    public var rightEarTip: Vec3

    // 4 Articulated Legs (3 joints each: root -> mid -> paw)
    public var flShoulder: Vec3
    public var flElbow: Vec3
    public var flPaw: Vec3

    public var frShoulder: Vec3
    public var frElbow: Vec3
    public var frPaw: Vec3

    public var blHip: Vec3
    public var blKnee: Vec3
    public var blPaw: Vec3

    public var brHip: Vec3
    public var brKnee: Vec3
    public var brPaw: Vec3

    // 8-segment tail chain (tail[0] attaches at rear pelvis)
    public var tail: [Vec3]

    // Whole-body transform modifiers (used for spinAndFall, purrAndTurn, roll, hops)
    public var rootOffset: Vec3
    public var extraYaw: Double
    public var bodyRoll: Double
    public var bodyPitch: Double

    // Facial & FX state
    public var expression: CatExpression
    public var mouthOpen: Double // 0...1
    public var blinkAmount: Double // 0 = open, 1 = closed
    public var fx: CatFXState

    /// Neutral standing pose with chibi proportions matching the Cat cursor silhouette.
    public static func neutralStanding() -> CatPose {
        CatPose(
            pelvis: Vec3(0.0, 0.35, -0.30),
            spineMid: Vec3(0.0, 0.39, -0.02),
            chest: Vec3(0.0, 0.43, 0.25),
            neck: Vec3(0.0, 0.56, 0.34),
            head: Vec3(0.0, 0.76, 0.40),
            headPitch: 0,
            headRoll: 0,
            headYaw: 0,
            leftEarBase: Vec3(0.17, 0.19, 0.0),
            leftEarTip: Vec3(0.24, 0.45, 0.02),
            rightEarBase: Vec3(-0.17, 0.19, 0.0),
            rightEarTip: Vec3(-0.24, 0.45, 0.02),
            flShoulder: Vec3(0.135, 0.36, 0.24),
            flElbow: Vec3(0.14, 0.20, 0.26),
            flPaw: Vec3(0.135, 0.07, 0.28),
            frShoulder: Vec3(-0.135, 0.36, 0.24),
            frElbow: Vec3(-0.14, 0.20, 0.26),
            frPaw: Vec3(-0.135, 0.07, 0.28),
            blHip: Vec3(0.155, 0.34, -0.29),
            blKnee: Vec3(0.165, 0.19, -0.34),
            blPaw: Vec3(0.145, 0.07, -0.28),
            brHip: Vec3(-0.155, 0.34, -0.29),
            brKnee: Vec3(-0.165, 0.19, -0.34),
            brPaw: Vec3(-0.145, 0.07, -0.28),
            tail: defaultTail(sway: 0, lift: 0),
            rootOffset: .zero,
            extraYaw: 0,
            bodyRoll: 0,
            bodyPitch: 0,
            expression: .neutral,
            mouthOpen: 0,
            blinkAmount: 0,
            fx: CatFXState()
        )
    }

    /// Generates an 8-joint upright graceful J/S-curve banner tail starting near rear pelvis.
    public static func defaultTail(sway: Double, lift: Double, droop: Double = 0, curlSide: Double = 0) -> [Vec3] {
        var joints: [Vec3] = []
        joints.reserveCapacity(8)
        for i in 0..<8 {
            let u = Double(i) / 7.0
            // Sweeps back smoothly from pelvis, then curves gracefully upward with subtle tip hook
            let sweepOut = sin(u * .pi * 0.78) * 0.36 + u * 0.16 * droop
            let baseZ = -0.40 - sweepOut + pow(u, 3.0) * (0.14 * (1.0 - droop))
            let baseY = 0.38 + pow(u, 1.45) * (0.78 + lift) - u * droop * 0.56
            let sideX = sin(u * .pi * 1.15) * sway * u + curlSide * pow(u, 1.3)
            let yClamped = max(0.07, baseY)
            joints.append(Vec3(sideX, yClamped, baseZ))
        }
        return joints
    }

    /// Transforms a head-local point (eyes, ears, mouth, forehead) into cat-local 3D space.
    public func headToLocal(_ p: Vec3) -> Vec3 {
        let r = p.rotatedZ(headRoll).rotatedX(headPitch).rotatedY(headYaw)
        return head + r
    }

    /// Transforms a head-local unit direction vector into cat-local 3D space.
    public func headDirToLocal(_ d: Vec3) -> Vec3 {
        d.rotatedZ(headRoll).rotatedX(headPitch).rotatedY(headYaw).normalized()
    }
}

/// Projected 2D point + depth & perspective scale returned by `CatProjection`.
public struct ProjectedPoint: Sendable {
    public var point: CGPoint
    public var depth: Double
    public var scale: Double

    public init(point: CGPoint, depth: Double, scale: Double) {
        self.point = point
        self.depth = depth
        self.scale = scale
    }
}

/// 3D-to-2D camera projection calibrated to match the Cat cursor elevated 3/4 viewpoint.
public struct CatProjection: Sendable {
    public let center: CGPoint
    public let pixelsPerUnit: Double
    public let yaw: Double
    public let bodyRoll: Double
    public let bodyPitch: Double
    public let rootOffset: Vec3
    public let cameraPitch: Double
    public let cameraDistance: Double

    public init(
        center: CGPoint,
        pixelsPerUnit: Double,
        yaw: Double,
        bodyRoll: Double = 0,
        bodyPitch: Double = 0,
        rootOffset: Vec3 = .zero,
        cameraPitch: Double = 0.42,
        cameraDistance: Double = 6.2
    ) {
        self.center = center
        self.pixelsPerUnit = pixelsPerUnit
        self.yaw = yaw
        self.bodyRoll = bodyRoll
        self.bodyPitch = bodyPitch
        self.rootOffset = rootOffset
        self.cameraPitch = cameraPitch
        self.cameraDistance = cameraDistance
    }

    /// Transforms a cat-local point into world space (after body roll/pitch, root offset, and yaw).
    @inlinable
    public func toWorld(_ local: Vec3) -> Vec3 {
        let pivot = Vec3(0, 0.36, 0)
        var v = local - pivot
        if abs(bodyRoll) > 1e-5 { v = v.rotatedZ(bodyRoll) }
        if abs(bodyPitch) > 1e-5 { v = v.rotatedX(bodyPitch) }
        v = v + pivot + rootOffset
        return v.rotatedY(yaw)
    }

    /// Transforms a cat-local direction vector into world space.
    @inlinable
    public func dirToWorld(_ dir: Vec3) -> Vec3 {
        var d = dir
        if abs(bodyRoll) > 1e-5 { d = d.rotatedZ(bodyRoll) }
        if abs(bodyPitch) > 1e-5 { d = d.rotatedX(bodyPitch) }
        return d.rotatedY(yaw).normalized()
    }

    /// Camera forward-toward-viewer unit vector in world space (used for eye visibility culling).
    @inlinable
    public var viewDirection: Vec3 {
        Vec3(0, sin(cameraPitch), cos(cameraPitch)).normalized()
    }

    /// Projects a cat-local 3D point into CoreGraphics (Y-up) 2D coordinates.
    @inlinable
    public func project(_ local: Vec3) -> ProjectedPoint {
        let w = toWorld(local)
        let cosP = cos(cameraPitch)
        let sinP = sin(cameraPitch)

        // Elevated camera looking down from +Z/+Y toward origin
        let cx = w.x
        let cy = w.y * cosP - w.z * sinP
        let cz = w.y * sinP + w.z * cosP

        let persp = cameraDistance / max(1.4, cameraDistance - cz)
        let screenX = center.x + CGFloat(cx * persp * pixelsPerUnit)
        let screenY = center.y + CGFloat(cy * persp * pixelsPerUnit)
        return ProjectedPoint(point: CGPoint(x: screenX, y: screenY), depth: cz, scale: persp)
    }

    /// Projects a point already in world space (e.g., ground shadow anchors or floating FX).
    @inlinable
    public func projectWorld(_ w: Vec3) -> ProjectedPoint {
        let cosP = cos(cameraPitch)
        let sinP = sin(cameraPitch)
        let cx = w.x
        let cy = w.y * cosP - w.z * sinP
        let cz = w.y * sinP + w.z * cosP
        let persp = cameraDistance / max(1.4, cameraDistance - cz)
        let screenX = center.x + CGFloat(cx * persp * pixelsPerUnit)
        let screenY = center.y + CGFloat(cy * persp * pixelsPerUnit)
        return ProjectedPoint(point: CGPoint(x: screenX, y: screenY), depth: cz, scale: persp)
    }

    /// Standard anchor Y offset used identically by `CatRenderer` and paw-hotspot alignment.
    public static let renderAnchorYFactor: Double = 0.42

    /// Local 3D contact point directly in front of the cat's front paws.
    /// Kept unified across idle, walk, run, click, drag, and roll so the dot sits cleanly
    /// in front of the paws while chasing/resting, and clicking/dragging strikes right onto the dot
    /// with zero position jumping when entering or leaving Roll.
    public static func pawContactAnchor(for clip: CatClip) -> Vec3 {
        Vec3(0.0, 0.06, 0.58)
    }

    /// Returns the exact screen-space displacement from a render rect's center `(midX, midY)`
    /// to the given cat-local 3D point (e.g. front paw strike point), matching `CatRenderer.draw`.
    public static func screenOffsetFromCenter(
        localPoint: Vec3,
        yaw: Double,
        pixelsPerUnit: Double,
        bodyRoll: Double = 0,
        bodyPitch: Double = 0,
        rootOffset: Vec3 = .zero
    ) -> CGPoint {
        let proj = CatProjection(
            center: CGPoint(x: 0, y: -CGFloat(pixelsPerUnit * renderAnchorYFactor)),
            pixelsPerUnit: pixelsPerUnit,
            yaw: yaw,
            bodyRoll: bodyRoll,
            bodyPitch: bodyPitch,
            rootOffset: rootOffset
        )
        return proj.project(localPoint).point
    }
}
