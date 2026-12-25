import Foundation

/// All 16 procedural animation clips matching the Cat cursor mechanism catalog.
public enum CatClip: String, CaseIterable, Codable, Sendable, Identifiable {
    case idle
    case walk
    case run
    case sit
    case loading
    case lieDown
    case sleep
    case wakeUp
    case leftPaw
    case rightPaw
    case bothPaws
    case drag
    case spinAndFall
    case purrAndTurn
    case stretch
    case meow
    case roll

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .idle: return "Idle"
        case .walk: return "Walk"
        case .run: return "Run"
        case .sit: return "Sit"
        case .loading: return "Loading"
        case .lieDown: return "Lie down"
        case .sleep: return "Sleep"
        case .wakeUp: return "Wake up"
        case .leftPaw: return "Left paw"
        case .rightPaw: return "Right paw"
        case .bothPaws: return "Both paws"
        case .drag: return "Drag"
        case .spinAndFall: return "Spin and fall"
        case .purrAndTurn: return "Purr and turn"
        case .stretch: return "Stretch"
        case .meow: return "Meow"
        case .roll: return "Roll"
        }
    }

    /// Logical frame count used for the Mechanism scrubber and Sprite sheet views.
    public var frameCount: Int {
        switch self {
        case .idle: return 24
        case .walk: return 16
        case .run: return 12
        case .sit: return 32
        case .loading: return 24
        case .lieDown: return 16
        case .sleep: return 32
        case .wakeUp: return 16
        case .leftPaw: return 16
        case .rightPaw: return 16
        case .bothPaws: return 20
        case .drag: return 16
        case .spinAndFall: return 32
        case .purrAndTurn: return 40
        case .stretch: return 24
        case .meow: return 28
        case .roll: return 16
        }
    }

    /// Base playback duration in seconds for a full cycle at 1.0x speed.
    public var duration: Double {
        switch self {
        case .idle: return 1.8
        case .walk: return 0.62
        case .run: return 0.42
        case .sit: return 2.2
        case .loading: return 1.5
        case .lieDown: return 0.82
        case .sleep: return 2.6
        case .wakeUp: return 1.55
        case .leftPaw: return 0.24
        case .rightPaw: return 0.24
        case .bothPaws: return 0.29
        case .drag: return 0.46
        case .spinAndFall: return 1.45
        case .purrAndTurn: return 1.65
        case .stretch: return 1.20
        case .meow: return 1.10
        case .roll: return 0.56
        }
    }

    /// Whether this clip loops continuously rather than finishing as a one-shot action.
    public var loops: Bool {
        switch self {
        case .idle, .walk, .run, .sit, .loading, .sleep, .roll, .drag:
            return true
        case .lieDown, .wakeUp, .leftPaw, .rightPaw, .bothPaws, .spinAndFall, .purrAndTurn, .stretch, .meow:
            return false
        }
    }
}

/// Available feline coat palettes.
public enum CatCoat: String, CaseIterable, Codable, Sendable, Identifiable {
    case black
    case orange
    case tuxedo
    case white
    case gray

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .black: return "Black"
        case .orange: return "Orange"
        case .tuxedo: return "Tuxedo"
        case .white: return "Snow"
        case .gray: return "Tabby"
        }
    }
}

/// Positioning mode of the cat overlay relative to the macOS pointer hotspot.
public enum CursorFollowMode: String, CaseIterable, Codable, Sendable, Identifiable {
    case onPointer
    case companion

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .onPointer: return "On cursor"
        case .companion: return "Companion"
        }
    }

    /// Screen-space extra offset in points applied in addition to paw-hotspot alignment.
    public var offsetPoints: CGPoint {
        switch self {
        case .onPointer:
            return .zero
        case .companion:
            return CGPoint(x: 28, y: -22)
        }
    }
}

/// Visual style of the independent zero-lag pointer dot that the cat chases.
public enum PointerDotStyle: String, CaseIterable, Codable, Sendable, Identifiable {
    case off
    case classic
    case laser

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .off: return "Off"
        case .classic: return "Dot"
        case .laser: return "Laser"
        }
    }
}

/// Lightweight 3D vector used by the procedural skeleton and projection pipeline.
public struct Vec3: Equatable, Sendable {
    public var x: Double
    public var y: Double
    public var z: Double

    public static let zero = Vec3(0, 0, 0)

    @inlinable
    public init(_ x: Double, _ y: Double, _ z: Double) {
        self.x = x
        self.y = y
        self.z = z
    }

    @inlinable
    public static func + (lhs: Vec3, rhs: Vec3) -> Vec3 {
        Vec3(lhs.x + rhs.x, lhs.y + rhs.y, lhs.z + rhs.z)
    }

    @inlinable
    public static func - (lhs: Vec3, rhs: Vec3) -> Vec3 {
        Vec3(lhs.x - rhs.x, lhs.y - rhs.y, lhs.z - rhs.z)
    }

    @inlinable
    public static func * (lhs: Vec3, rhs: Double) -> Vec3 {
        Vec3(lhs.x * rhs, lhs.y * rhs, lhs.z * rhs)
    }

    @inlinable
    public static func * (lhs: Double, rhs: Vec3) -> Vec3 {
        Vec3(lhs * rhs.x, lhs * rhs.y, lhs * rhs.z)
    }

    @inlinable
    public var length: Double {
        (x * x + y * y + z * z).squareRoot()
    }

    @inlinable
    public func normalized() -> Vec3 {
        let len = length
        guard len > 1e-6 else { return .zero }
        return Vec3(x / len, y / len, z / len)
    }

    @inlinable
    public func dot(_ other: Vec3) -> Double {
        x * other.x + y * other.y + z * other.z
    }

    @inlinable
    public func lerped(to target: Vec3, t: Double) -> Vec3 {
        Vec3(
            x + (target.x - x) * t,
            y + (target.y - y) * t,
            z + (target.z - z) * t
        )
    }

    /// Rotate around Y axis (yaw) by radians.
    @inlinable
    public func rotatedY(_ radians: Double) -> Vec3 {
        let c = cos(radians)
        let s = sin(radians)
        return Vec3(x * c + z * s, y, -x * s + z * c)
    }

    /// Rotate around X axis (pitch) by radians.
    @inlinable
    public func rotatedX(_ radians: Double) -> Vec3 {
        let c = cos(radians)
        let s = sin(radians)
        return Vec3(x, y * c - z * s, y * s + z * c)
    }

    /// Rotate around Z axis (roll) by radians.
    @inlinable
    public func rotatedZ(_ radians: Double) -> Vec3 {
        let c = cos(radians)
        let s = sin(radians)
        return Vec3(x * c - y * s, x * s + y * c, z)
    }
}

/// Facial expression states driven by clips and blink cycles.
public enum CatExpression: String, Sendable {
    case neutral
    case blink
    case happy
    case sleepy
    case asleep
    case meow
    case dizzy
    case loading
}

/// Sound cues emitted by the state machine for the audio engine.
public enum CatSoundCue: Equatable, Sendable {
    case meow(pitch: Float)
    case purr
    case pawTap(intensity: Float)
    case spinDizzy
    case rollWhoosh
    case wakeStretch
}

/// Live visual FX flags computed for a specific animation pose.
public struct CatFXState: Sendable {
    public var meowBubbleAlpha: Double = 0
    public var meowBubbleScale: Double = 1
    public var purrIntensity: Double = 0
    public var purrPhase: Double = 0
    public var dizzyIntensity: Double = 0
    public var dizzyPhase: Double = 0
    public var sleepZPhase: Double = 0
    public var sleepZAlpha: Double = 0
    public var loadingPhase: Double = 0
    public var loadingAlpha: Double = 0
    public var swatIntensity: Double = 0
    public var swatSide: Int = 0 // -1 left, 1 right, 2 both
    public var rollTuck: Double = 0 // 0 = normal cat, 1 = curled rolling ball
    public var rollSpinAngle: Double = 0

    public init() {}
}
