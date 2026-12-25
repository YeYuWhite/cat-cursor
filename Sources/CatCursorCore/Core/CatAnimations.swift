import Foundation

/// Procedural 3D keyframe evaluator for all 16 Cat cursor animation clips.
public enum CatAnimations {
    /// Evaluates a `CatPose` for any clip at normalized phase `t` (`0.0 ... 1.0`).
    /// - Parameters:
    ///   - clip: The animation clip to evaluate.
    ///   - progress: Normalized progress `0...1` (wrapped automatically for looping clips, clamped for one-shots).
    ///   - ambientTime: Continuous clock in seconds for micro-blinks and subtle ambient motion.
    public static func evaluate(clip: CatClip, progress: Double, ambientTime: Double = 0) -> CatPose {
        let t: Double
        if clip.loops {
            let wrapped = progress.truncatingRemainder(dividingBy: 1.0)
            t = wrapped < 0 ? wrapped + 1.0 : wrapped
        } else {
            t = min(max(progress, 0.0), 1.0)
        }

        switch clip {
        case .idle:
            return evalIdle(t: t)
        case .walk:
            return evalWalk(t: t)
        case .run:
            return evalRun(t: t)
        case .sit:
            return evalSit(t: t)
        case .loading:
            return evalLoading(t: t)
        case .lieDown:
            return evalLieDown(t: t)
        case .sleep:
            return evalSleep(t: t)
        case .wakeUp:
            return evalWakeUp(t: t)
        case .leftPaw:
            return evalSinglePaw(t: t, isLeft: true)
        case .rightPaw:
            return evalSinglePaw(t: t, isLeft: false)
        case .bothPaws:
            return evalBothPaws(t: t)
        case .drag:
            return evalDrag(t: t)
        case .spinAndFall:
            return evalSpinAndFall(t: t)
        case .purrAndTurn:
            return evalPurrAndTurn(t: t)
        case .stretch:
            return evalStretch(t: t)
        case .meow:
            return evalMeow(t: t)
        case .roll:
            return evalRoll(t: t)
        }
    }

    // MARK: - Math Helpers

    @inline(__always)
    private static func smoothstep(_ edge0: Double, _ edge1: Double, _ x: Double) -> Double {
        let u = min(max((x - edge0) / (edge1 - edge0), 0.0), 1.0)
        return u * u * (3.0 - 2.0 * u)
    }

    @inline(__always)
    private static func easeInOut(_ x: Double) -> Double {
        let u = min(max(x, 0.0), 1.0)
        return u < 0.5 ? 2 * u * u : 1 - pow(-2 * u + 2, 2) / 2
    }

    @inline(__always)
    private static func lerp(_ a: Double, _ b: Double, _ t: Double) -> Double {
        a + (b - a) * t
    }

    /// Interpolates smoothly between two complete poses.
    public static func blend(_ a: CatPose, _ b: CatPose, weight rawW: Double) -> CatPose {
        let w = min(max(rawW, 0.0), 1.0)
        if w <= 0.001 { return a }
        if w >= 0.999 { return b }

        var out = a
        out.pelvis = a.pelvis.lerped(to: b.pelvis, t: w)
        out.spineMid = a.spineMid.lerped(to: b.spineMid, t: w)
        out.chest = a.chest.lerped(to: b.chest, t: w)
        out.neck = a.neck.lerped(to: b.neck, t: w)
        out.head = a.head.lerped(to: b.head, t: w)
        out.headPitch = lerp(a.headPitch, b.headPitch, w)
        out.headRoll = lerp(a.headRoll, b.headRoll, w)
        out.headYaw = lerp(a.headYaw, b.headYaw, w)
        out.leftEarBase = a.leftEarBase.lerped(to: b.leftEarBase, t: w)
        out.leftEarTip = a.leftEarTip.lerped(to: b.leftEarTip, t: w)
        out.rightEarBase = a.rightEarBase.lerped(to: b.rightEarBase, t: w)
        out.rightEarTip = a.rightEarTip.lerped(to: b.rightEarTip, t: w)
        out.flShoulder = a.flShoulder.lerped(to: b.flShoulder, t: w)
        out.flElbow = a.flElbow.lerped(to: b.flElbow, t: w)
        out.flPaw = a.flPaw.lerped(to: b.flPaw, t: w)
        out.frShoulder = a.frShoulder.lerped(to: b.frShoulder, t: w)
        out.frElbow = a.frElbow.lerped(to: b.frElbow, t: w)
        out.frPaw = a.frPaw.lerped(to: b.frPaw, t: w)
        out.blHip = a.blHip.lerped(to: b.blHip, t: w)
        out.blKnee = a.blKnee.lerped(to: b.blKnee, t: w)
        out.blPaw = a.blPaw.lerped(to: b.blPaw, t: w)
        out.brHip = a.brHip.lerped(to: b.brHip, t: w)
        out.brKnee = a.brKnee.lerped(to: b.brKnee, t: w)
        out.brPaw = a.brPaw.lerped(to: b.brPaw, t: w)
        out.tail = zip(a.tail, b.tail).map { $0.lerped(to: $1, t: w) }
        out.rootOffset = a.rootOffset.lerped(to: b.rootOffset, t: w)
        out.extraYaw = lerp(a.extraYaw, b.extraYaw, w)
        out.bodyRoll = lerp(a.bodyRoll, b.bodyRoll, w)
        out.bodyPitch = lerp(a.bodyPitch, b.bodyPitch, w)
        out.mouthOpen = lerp(a.mouthOpen, b.mouthOpen, w)
        out.blinkAmount = lerp(a.blinkAmount, b.blinkAmount, w)
        out.expression = w < 0.5 ? a.expression : b.expression
        out.fx = w < 0.5 ? a.fx : b.fx
        return out
    }

    /// Computes simple 2-bone leg elbow/knee bend between hip/shoulder and target paw.
    private static func legMid(root: Vec3, paw: Vec3, forwardBend: Double, sideBias: Double) -> Vec3 {
        let mid = root.lerped(to: paw, t: 0.5)
        return Vec3(mid.x + sideBias, mid.y + 0.02, mid.z + forwardBend)
    }

    // MARK: - 1. Idle

    private static func evalIdle(t: Double) -> CatPose {
        var p = CatPose.neutralStanding()
        let breath = sin(t * .pi * 2)
        p.chest.y += breath * 0.018
        p.spineMid.y += breath * 0.015
        p.neck.y += breath * 0.016
        p.head.y += breath * 0.020
        p.headPitch = breath * 0.03
        p.headRoll = sin(t * .pi * 2 + 0.6) * 0.035

        // Subtle ear twitch near t = 0.35
        let twitch = exp(-pow((t - 0.35) * 22.0, 2))
        p.rightEarTip.x -= twitch * 0.06
        p.rightEarTip.y -= twitch * 0.05

        // Natural blink near t = 0.78
        let blink = exp(-pow((t - 0.78) * 26.0, 2))
        p.blinkAmount = blink > 0.25 ? min(1.0, (blink - 0.25) / 0.65) : 0
        if p.blinkAmount > 0.7 { p.expression = .blink }

        p.tail = CatPose.defaultTail(sway: sin(t * .pi * 2) * 0.16, lift: breath * 0.04)
        return p
    }

    // MARK: - 2. Walk (calm, upright, forward-propelling 4-beat stroll)

    private static func evalWalk(t: Double) -> CatPose {
        var p = CatPose.neutralStanding()
        let tau = .pi * 2.0
        let bob = abs(sin(t * tau)) * 0.030
        p.rootOffset.y = bob
        p.head.y += sin(t * tau * 2) * 0.012
        p.headPitch = -0.02 + sin(t * tau) * 0.025
        p.headRoll = sin(t * tau) * 0.032
        p.spineMid.x = sin(t * tau) * 0.016

        // Forward-propelling gait:
        // Swing phase (ang in 0...pi): sin > 0 (foot lifted), -cos moves BACK -> FRONT (+Z)
        // Stance phase (ang in pi...2pi): dy == 0 (planted on ground), -cos pushes FRONT -> BACK (-Z)
        func stridePaw(base: Vec3, phase: Double, strideZ: Double, liftY: Double) -> Vec3 {
            let ph = (t + phase).truncatingRemainder(dividingBy: 1.0)
            let ang = ph * tau
            let dz = -cos(ang) * strideZ
            let dy = max(0, sin(ang)) * liftY
            return Vec3(base.x, base.y + dy, base.z + dz)
        }

        // Authentic lateral-sequence 4-beat feline walk (FL -> BR -> FR -> BL)
        p.flPaw = stridePaw(base: p.flPaw, phase: 0.00, strideZ: 0.16, liftY: 0.10)
        p.brPaw = stridePaw(base: p.brPaw, phase: 0.25, strideZ: 0.15, liftY: 0.09)
        p.frPaw = stridePaw(base: p.frPaw, phase: 0.50, strideZ: 0.16, liftY: 0.10)
        p.blPaw = stridePaw(base: p.blPaw, phase: 0.75, strideZ: 0.15, liftY: 0.09)

        p.flElbow = legMid(root: p.flShoulder, paw: p.flPaw, forwardBend: -0.025, sideBias: 0.01)
        p.frElbow = legMid(root: p.frShoulder, paw: p.frPaw, forwardBend: -0.025, sideBias: -0.01)
        p.blKnee = legMid(root: p.blHip, paw: p.blPaw, forwardBend: -0.04, sideBias: 0.012)
        p.brKnee = legMid(root: p.brHip, paw: p.brPaw, forwardBend: -0.04, sideBias: -0.012)

        p.tail = CatPose.defaultTail(sway: sin(t * tau + 0.5) * 0.18, lift: 0.08 + sin(t * tau * 2) * 0.025)
        return p
    }

    // MARK: - 3. Run (in-phase forward-propelling airborne feline rotary gallop!)

    private static func evalRun(t: Double) -> CatPose {
        var p = CatPose.neutralStanding()
        let tau = .pi * 2.0
        let ang = t * tau

        // `ext = -cos(ang)`:
        // t = 0.0 (ext = -1): mid-air spring gather (front pulled back, hind tucked forward)
        // t = 0.5 (ext = +1): full airborne horizontal leap (front extended far forward, hind kicked far back)
        let ext = -cos(ang)
        let liftHop = 0.07 + max(0, sin(ang)) * 0.14 + max(0, -sin(ang)) * 0.08
        p.rootOffset.y = liftHop
        p.bodyPitch = -sin(ang) * 0.22

        // Spine stretches & gathers cleanly in phase with leg propulsion
        p.chest.z += 0.04 + ext * 0.14
        p.chest.y -= ext * 0.035
        p.pelvis.z -= 0.04 + ext * 0.14
        p.spineMid.y += max(0, -ext) * 0.10 - max(0, ext) * 0.03
        p.neck.z += 0.06 + ext * 0.14
        p.head.z += 0.12 + ext * 0.13
        p.head.y -= 0.06 - max(0, -ext) * 0.04
        p.headPitch = -0.08 + sin(ang) * 0.12

        // Sleek swept-back ears
        p.leftEarTip.z -= 0.14
        p.leftEarTip.y -= 0.07
        p.rightEarTip.z -= 0.14
        p.rightEarTip.y -= 0.07

        // Forward-propelling gallop paws: lifted during -Z -> +Z swing, low pushing +Z -> -Z during stance!
        func gallopPaw(base: Vec3, phase: Double, reach: Double, lift: Double) -> Vec3 {
            let ph = (t + phase).truncatingRemainder(dividingBy: 1.0) * tau
            let dz = -cos(ph) * reach
            let dy = max(0, sin(ph)) * lift
            return Vec3(base.x, base.y + dy, base.z + dz)
        }

        // Front pair swings forward high (t: 0..0.5) & pulls backward (t: 0.5..1.0)
        p.flPaw = gallopPaw(base: p.flPaw, phase: 0.00, reach: 0.34, lift: 0.16)
        p.frPaw = gallopPaw(base: p.frPaw, phase: 0.10, reach: 0.33, lift: 0.15)
        // Hind pair drives backward launching the leap (t: 0..0.5) & tucks forward high (t: 0.5..1.0)
        p.blPaw = gallopPaw(base: p.blPaw, phase: 0.50, reach: 0.34, lift: 0.16)
        p.brPaw = gallopPaw(base: p.brPaw, phase: 0.60, reach: 0.33, lift: 0.15)

        p.flShoulder.z = p.chest.z
        p.frShoulder.z = p.chest.z
        p.blHip.z = p.pelvis.z
        p.brHip.z = p.pelvis.z

        p.flElbow = legMid(root: p.flShoulder, paw: p.flPaw, forwardBend: -0.02, sideBias: 0.015)
        p.frElbow = legMid(root: p.frShoulder, paw: p.frPaw, forwardBend: -0.02, sideBias: -0.015)
        p.blKnee = legMid(root: p.blHip, paw: p.blPaw, forwardBend: -0.05, sideBias: 0.02)
        p.brKnee = legMid(root: p.brHip, paw: p.brPaw, forwardBend: -0.05, sideBias: -0.02)

        // Diagonal streamlined tail (video 00:40.000 & site_obs_3_fast_run!)
        var tail: [Vec3] = []
        for i in 0..<8 {
            let u = Double(i) / 7.0
            let tz = p.pelvis.z - 0.12 - u * 0.68
            let ty = p.pelvis.y + 0.04 + u * 0.54 + sin(ang - u * 1.4) * 0.05 * u
            let tx = sin(ang + u * 1.6) * 0.06 * u
            tail.append(Vec3(tx, max(0.10, ty), tz))
        }
        p.tail = tail
        return p
    }

    // MARK: - 4. Sit

    private static func evalSit(t: Double) -> CatPose {
        var p = CatPose.neutralStanding()
        let breath = sin(t * .pi * 2)

        // Upright classic seated cat silhouette
        p.pelvis = Vec3(0, 0.20, -0.18)
        p.spineMid = Vec3(0, 0.38, -0.07)
        p.chest = Vec3(0, 0.56 + breath * 0.012, 0.05)
        p.neck = Vec3(0, 0.70 + breath * 0.014, 0.10)
        p.head = Vec3(0, 0.90 + breath * 0.016, 0.14)
        p.headPitch = 0.03 + breath * 0.025
        p.headRoll = sin(t * .pi * 2) * 0.03

        // Front legs straight down neatly together
        p.flShoulder = Vec3(0.115, 0.50, 0.10)
        p.flElbow = Vec3(0.105, 0.28, 0.15)
        p.flPaw = Vec3(0.095, 0.07, 0.20)
        p.frShoulder = Vec3(-0.115, 0.50, 0.10)
        p.frElbow = Vec3(-0.105, 0.28, 0.15)
        p.frPaw = Vec3(-0.095, 0.07, 0.20)

        // Hind haunches tucked snugly on the floor
        p.blHip = Vec3(0.16, 0.22, -0.17)
        p.blKnee = Vec3(0.18, 0.15, 0.01)
        p.blPaw = Vec3(0.15, 0.07, 0.04)
        p.brHip = Vec3(-0.16, 0.22, -0.17)
        p.brKnee = Vec3(-0.18, 0.15, 0.01)
        p.brPaw = Vec3(-0.15, 0.07, 0.04)

        // Tail sweeping gracefully along the ground to cat's left (viewer's right at canonical perch!)
        var tail: [Vec3] = []
        let tipWag = sin(t * .pi * 2) * 0.06
        for i in 0..<8 {
            let u = Double(i) / 7.0
            let tx = u * 0.62 + sin(u * .pi) * 0.06
            let ty = 0.075 + pow(u, 2.2) * 0.04 + (1 - u) * 0.065
            let tz = -0.24 - u * 0.22 + tipWag * u
            tail.append(Vec3(tx, ty, tz))
        }
        p.tail = tail

        // Gentle curved blink
        let blink = exp(-pow((t - 0.66) * 24.0, 2))
        p.blinkAmount = blink > 0.25 ? min(1.0, (blink - 0.25) / 0.65) : 0
        if p.blinkAmount > 0.7 { p.expression = .blink }

        return p
    }

    /// Stand-up anticipation pose when perking up out of Sit on a micro-move (`d2_sit4px`, `d2_sit_start`).
    public static func evaluateSitStandUpAnticipation(weight: Double) -> CatPose {
        let w = min(max(weight, 0.0), 1.0)
        var p = CatPose.neutralStanding()
        p.pelvis = Vec3(0.0, 0.37, -0.27)
        p.spineMid = Vec3(0.0, 0.41, -0.01)
        p.chest = Vec3(0.0, 0.40, 0.27)
        p.head = Vec3(0.0, 0.71, 0.44)
        p.headPitch = 0.05
        p.flPaw = Vec3(0.13, 0.07, 0.34)
        p.frPaw = Vec3(-0.13, 0.07, 0.34)
        p.flElbow = legMid(root: p.flShoulder, paw: p.flPaw, forwardBend: -0.02, sideBias: 0.01)
        p.frElbow = legMid(root: p.frShoulder, paw: p.frPaw, forwardBend: -0.02, sideBias: -0.01)
        // Tail flares backward-horizontally as the cat pushes off from its haunches!
        p.tail = CatPose.defaultTail(sway: 0, lift: -0.28, droop: 0.56)
        return blend(CatPose.neutralStanding(), p, weight: w)
    }

    // MARK: - 5. Loading

    private static func evalLoading(t: Double) -> CatPose {
        var p = evalSit(t: t)
        // Curious attentive tilt with spinning forehead indicator
        p.headRoll = sin(t * .pi * 2) * 0.11
        p.headPitch = -0.05
        p.expression = .loading
        p.blinkAmount = 0
        p.fx.loadingAlpha = 1.0
        p.fx.loadingPhase = t
        return p
    }

    // MARK: - 6. Lie down (2-stage: sphinx forelegs-forward crouch -> drowsy flat-lidded loaf! f5_sleep_03..04)

    private static func evalLieDown(t: Double) -> CatPose {
        let sit = evalSit(t: 0)
        var sphinx = CatPose.neutralStanding()
        sphinx.pelvis = Vec3(0.12, 0.22, -0.24)
        sphinx.spineMid = Vec3(0.10, 0.30, -0.04)
        sphinx.chest = Vec3(0.04, 0.31, 0.16)
        sphinx.neck = Vec3(0.01, 0.40, 0.26)
        sphinx.head = Vec3(-0.02, 0.53, 0.34)
        sphinx.headPitch = 0.10
        sphinx.flShoulder = Vec3(0.12, 0.26, 0.18)
        sphinx.flElbow = Vec3(0.11, 0.12, 0.28)
        sphinx.flPaw = Vec3(0.10, 0.06, 0.38)
        sphinx.frShoulder = Vec3(-0.10, 0.26, 0.18)
        sphinx.frElbow = Vec3(-0.10, 0.12, 0.28)
        sphinx.frPaw = Vec3(-0.09, 0.06, 0.38)
        sphinx.blHip = Vec3(0.18, 0.21, -0.22)
        sphinx.blKnee = Vec3(0.20, 0.13, -0.06)
        sphinx.blPaw = Vec3(0.16, 0.06, 0.02)
        sphinx.brHip = Vec3(-0.04, 0.21, -0.24)
        sphinx.brKnee = Vec3(-0.04, 0.13, -0.08)
        sphinx.brPaw = Vec3(-0.02, 0.06, 0.00)
        sphinx.tail = sit.tail
        sphinx.expression = .neutral

        let drowsyLoaf = evalSleepBase(breath: 0, eyesAsleep: false)
        if t < 0.46 {
            let k = easeInOut(t / 0.46)
            var p = blend(sit, sphinx, weight: k)
            p.expression = .neutral
            return p
        } else {
            let k = easeInOut((t - 0.46) / 0.54)
            var p = blend(sphinx, drowsyLoaf, weight: k)
            p.expression = k > 0.28 ? .sleepy : .neutral
            return p
        }
    }

    // MARK: - 7. Sleep (wide 1.55:1 horizontal bread-loaf matching catcursor.space f5_sleep_05..10!)

    private static func evalSleepBase(breath: Double, eyesAsleep: Bool) -> CatPose {
        var p = CatPose.neutralStanding()
        // At canonical yaw (-0.52), +Z maps down-left and +X maps right-front:
        // Shifted back by -0.15 along Z so the cursor dot sits cleanly in front of the sleeping nose (zero overlap!)
        // Head rests low on viewer-left with crisp tall pointed ears;
        // Spine & plump rounded haunch sweep WIDE to viewer-right (~1.55:1 horizontal loaf) with visible breathing swell!
        p.pelvis = Vec3(0.24, 0.25 + breath * 0.022, -0.42)
        p.spineMid = Vec3(0.26, 0.33 + breath * 0.042, -0.21)
        p.chest = Vec3(0.14, 0.29 + breath * 0.030, -0.03)
        p.neck = Vec3(0.04, 0.27 + breath * 0.014, 0.09)
        p.head = Vec3(-0.04, 0.30 + breath * 0.010, 0.19)
        p.headPitch = 0.09
        p.headRoll = -0.10
        p.headYaw = 0.10

        // Tall, crisp pointed ears standing clearly above the lowered sleeping head (f5_sleep_06..10!)
        p.leftEarBase = Vec3(0.16, 0.19, 0.00)
        p.leftEarTip = Vec3(0.23, 0.49, 0.01)
        p.rightEarBase = Vec3(-0.16, 0.19, 0.00)
        p.rightEarTip = Vec3(-0.24, 0.48, 0.01)

        // Front paws tucked snugly under chin & chest
        p.flShoulder = Vec3(0.14, 0.20, 0.01)
        p.flElbow = Vec3(0.10, 0.10, 0.09)
        p.flPaw = Vec3(0.05, 0.06, 0.13)
        p.frShoulder = Vec3(-0.04, 0.20, 0.01)
        p.frElbow = Vec3(-0.06, 0.10, 0.09)
        p.frPaw = Vec3(-0.08, 0.06, 0.13)

        // Hind haunches folded seamlessly inside the plump right-hand dome
        p.blHip = Vec3(0.28, 0.21, -0.37)
        p.blKnee = Vec3(0.29, 0.12, -0.23)
        p.blPaw = Vec3(0.22, 0.06, -0.13)
        p.brHip = Vec3(0.12, 0.20, -0.41)
        p.brKnee = Vec3(0.12, 0.11, -0.27)
        p.brPaw = Vec3(0.10, 0.06, -0.17)

        // Tail wraps snugly around the right flank and tucks cleanly along the front-right lower rim!
        var tail: [Vec3] = []
        for i in 0..<8 {
            let u = Double(i) / 7.0
            let ang = u * .pi * 0.96
            let tx = 0.30 + sin(ang) * 0.16 - pow(u, 1.6) * 0.18
            let tz = -0.47 + (1.0 - cos(ang)) * 0.27
            let ty = 0.11 - u * 0.03 + sin(ang) * 0.02
            tail.append(Vec3(tx, max(0.065, ty), tz))
        }
        p.tail = tail
        p.expression = eyesAsleep ? .asleep : .sleepy
        return p
    }

    private static func evalSleep(t: Double) -> CatPose {
        // Gentle slow inhale-exhale curve (slight linger at exhale like a cozy sleeping cat)
        let breath = sin(t * .pi * 2.0 - .pi * 0.3)
        var p = evalSleepBase(breath: breath, eyesAsleep: true)
        p.fx.sleepZAlpha = 1.0
        p.fx.sleepZPhase = t
        return p
    }

    // MARK: - 8. Wake up (3-stage: pop eyes open in loaf -> deep closed-eyes play-bow stretch -> stand tall! c_sleep_nudge18)

    private static func evalWakeUp(t: Double) -> CatPose {
        let sleeping = evalSleepBase(breath: 0, eyesAsleep: true)
        var awakeLoaf = evalSleepBase(breath: 0, eyesAsleep: false)
        awakeLoaf.head.y += 0.06
        awakeLoaf.headPitch = -0.04
        awakeLoaf.headRoll = -0.04
        awakeLoaf.expression = .neutral

        var peakStretch = evalStretchPeak()
        peakStretch.expression = .asleep // Blissful closed eyes at peak stretch (c_sleep_nudge18_06..07!)
        let stand = CatPose.neutralStanding()

        if t < 0.22 {
            // Stage 1 (0..0.34s): Stay curled in loaf while golden eyes snap wide open!
            let k = easeInOut(t / 0.22)
            var p = blend(sleeping, awakeLoaf, weight: k)
            p.expression = t < 0.05 ? .asleep : .neutral
            p.fx.sleepZAlpha = max(0, 1.0 - k * 3.0)
            p.fx.sleepZPhase = t
            return p
        } else if t < 0.44 {
            // Stage 2a (0.34..0.68s): Rise & dip chest forward into deep play-bow stretch
            let k = easeInOut((t - 0.22) / 0.22)
            var p = blend(awakeLoaf, peakStretch, weight: k)
            p.expression = k > 0.62 ? .asleep : .neutral
            return p
        } else if t < 0.78 {
            // Stage 2b (0.68..1.21s): Luxurious hold at peak stretch with closed crescent eyes & quivering high tail!
            let holdU = (t - 0.44) / 0.34
            var p = peakStretch
            p.chest.y -= sin(holdU * .pi) * 0.025
            p.pelvis.y += sin(holdU * .pi) * 0.025
            p.flPaw.z += sin(holdU * .pi) * 0.03
            p.frPaw.z += sin(holdU * .pi) * 0.03
            p.tail = CatPose.defaultTail(sway: sin(holdU * .pi * 4.0) * 0.06, lift: 0.30)
            p.expression = .asleep
            return p
        } else {
            // Stage 3 (1.21..1.55s): Open eyes and rise smoothly onto all fours!
            let k = easeInOut((t - 0.78) / 0.22)
            var p = blend(peakStretch, stand, weight: k)
            p.expression = k < 0.25 ? .asleep : .neutral
            return p
        }
    }

    // MARK: - 9 & 10. Left paw / Right paw (snappy 0.24s whip-slap matching sheet_D1!)

    private static func evalSinglePaw(t: Double, isLeft: Bool) -> CatPose {
        var p = CatPose.neutralStanding()
        let sign = isLeft ? 1.0 : -1.0

        // Phase 1 (0.00..0.24): Explosive windup (cock paw high, lean back, whip tail horizontally behind!)
        // Phase 2 (0.24..0.54): Full forebody lunge-bow slap dead-center onto dot (0, 0.06, 0.58) + vertical tail snap + comic sparks!
        // Phase 3 (0.54..1.00): Elastic spring recovery back to standing
        let pawPos: Vec3
        let chestYDelta: Double
        let chestZDelta: Double
        let headYDelta: Double
        let headZDelta: Double
        let pelvisYDelta: Double
        let tiltRoll: Double
        let torsoTwist: Double
        let tailDroop: Double
        let tailLift: Double
        let tailSway: Double
        let tailCurlSide: Double
        let swatFlash: Double

        // Left paw cocks clearly outside right cheek; Right paw flings dramatically wider & higher with torso twist (`d1_rc` vs `d1_lc`)
        let windupX = isLeft ? 0.34 : -0.40
        let windupY = isLeft ? 0.66 : 0.69
        let windupZ = isLeft ? 0.24 : 0.38
        let twistPeak = isLeft ? -0.08 : 0.18

        if t < 0.24 {
            let k = easeInOut(t / 0.24)
            pawPos = Vec3(
                lerp(sign * 0.135, windupX, k),
                lerp(0.07, windupY, k),
                lerp(0.28, windupZ, k)
            )
            chestYDelta = k * 0.13
            chestZDelta = -k * 0.05
            headYDelta = k * 0.12
            headZDelta = -k * 0.04
            pelvisYDelta = -k * 0.03
            tiltRoll = -sign * 0.18 * k
            torsoTwist = twistPeak * k
            tailDroop = 0.48 * k
            tailLift = -0.18 * k
            tailSway = -sign * 0.14 * k
            tailCurlSide = 0.50 * k
            swatFlash = 0
        } else if t < 0.54 {
            let k = easeInOut((t - 0.24) / 0.30)
            let snapK = pow(k, 0.72)
            pawPos = Vec3(
                lerp(windupX, sign * 0.025, snapK),
                lerp(windupY, 0.06, pow(k, 0.68)),
                lerp(windupZ, 0.58, snapK)
            )
            // Forebody plunges forward-down onto dot while rump stays up (`d1_lc1_02_70ms`!)
            chestYDelta = lerp(0.13, -0.13, snapK)
            chestZDelta = lerp(-0.05, 0.09, snapK)
            headYDelta = lerp(0.12, -0.14, snapK)
            headZDelta = lerp(-0.04, 0.11, snapK)
            pelvisYDelta = lerp(-0.03, 0.045, snapK)
            tiltRoll = lerp(-sign * 0.18, sign * 0.11, snapK)
            torsoTwist = lerp(twistPeak, -sign * 0.05, snapK)
            // Tail whips from sweeping counterweight -> straight vertical exclamation mark!
            tailDroop = lerp(0.48, 0.0, snapK)
            tailLift = lerp(-0.18, 0.28, snapK)
            tailSway = lerp(-sign * 0.14, sign * 0.06, snapK)
            tailCurlSide = lerp(0.50, 0.0, snapK)
            swatFlash = k > 0.24 ? sin(((k - 0.24) / 0.76) * .pi) : 0
        } else {
            let k = easeInOut((t - 0.54) / 0.46)
            pawPos = Vec3(
                lerp(sign * 0.025, sign * 0.135, k),
                lerp(0.06, 0.07, k),
                lerp(0.58, 0.28, k)
            )
            chestYDelta = lerp(-0.13, 0.0, k)
            chestZDelta = lerp(0.09, 0.0, k)
            headYDelta = lerp(-0.14, 0.0, k)
            headZDelta = lerp(0.11, 0.0, k)
            pelvisYDelta = lerp(0.045, 0.0, k)
            tiltRoll = lerp(sign * 0.11, 0.0, k)
            torsoTwist = lerp(-sign * 0.05, 0.0, k)
            tailDroop = 0
            tailLift = lerp(0.28, 0.0, k)
            tailSway = lerp(sign * 0.06, 0.0, k)
            tailCurlSide = 0
            swatFlash = max(0, (1.0 - k * 3.8)) * 0.42
        }

        p.pelvis.y += pelvisYDelta
        p.spineMid.y += (pelvisYDelta + chestYDelta) * 0.45
        p.chest.y += chestYDelta
        p.chest.z += chestZDelta
        p.neck.y += chestYDelta * 0.92
        p.neck.z += chestZDelta * 0.95
        p.head.y += headYDelta
        p.head.z += headZDelta
        p.headPitch = chestYDelta < 0 ? (-chestYDelta * 1.15) : (-chestYDelta * 0.75)
        p.headYaw = sign * 0.14 * (1.0 - abs(t - 0.38))
        p.headRoll = tiltRoll
        p.bodyRoll = tiltRoll * 0.42
        p.extraYaw = torsoTwist

        if isLeft {
            p.flShoulder.y += chestYDelta * 0.85
            p.flShoulder.z += chestZDelta
            p.flPaw = pawPos
            p.flElbow = legMid(root: p.flShoulder, paw: p.flPaw, forwardBend: 0.03, sideBias: 0.07)
            p.frShoulder.y += chestYDelta * 0.65
            p.frShoulder.z += chestZDelta * 0.6
        } else {
            p.frShoulder.y += chestYDelta * 0.85
            p.frShoulder.z += chestZDelta
            p.frPaw = pawPos
            p.frElbow = legMid(root: p.frShoulder, paw: p.frPaw, forwardBend: 0.03, sideBias: -0.07)
            p.flShoulder.y += chestYDelta * 0.65
            p.flShoulder.z += chestZDelta * 0.6
        }

        p.tail = CatPose.defaultTail(sway: tailSway, lift: tailLift, droop: tailDroop, curlSide: tailCurlSide)
        p.fx.swatIntensity = swatFlash
        p.fx.swatSide = isLeft ? -1 : 1
        return p
    }

    // MARK: - 11. Both paws (airborne Y-pose hop -> double-paw slam onto dot -> bouncy recovery! d1_mc_00..04)

    private static func evalBothPaws(t: Double) -> CatPose {
        var p = CatPose.neutralStanding()

        let rear: Double
        let pawY: Double
        let pawZ: Double
        let spreadX: Double
        let hopY: Double
        let tailDroop: Double
        let tailLift: Double
        let tailCurlSide: Double
        let swatFlash: Double

        if t < 0.28 {
            // Explosive airborne Y-pose hop! Whole body lifts slightly off floor (shadow shrinks!)
            let k = easeInOut(t / 0.28)
            rear = k
            pawY = lerp(0.07, 0.72, k)
            pawZ = lerp(0.28, 0.34, k)
            spreadX = lerp(0.135, 0.43, k)
            hopY = sin(k * .pi * 0.78) * 0.25
            tailDroop = 0.46 * k
            tailLift = -0.14 * k
            tailCurlSide = 0.52 * k
            swatFlash = 0
        } else if t < 0.56 {
            // Slam both paws straight down onto exact dot anchor (z = 0.58) with deep chest lunge!
            let k = easeInOut((t - 0.28) / 0.28)
            let snapK = pow(k, 0.72)
            rear = lerp(1.0, -0.45, snapK)
            pawY = lerp(0.72, 0.06, pow(k, 0.70))
            pawZ = lerp(0.34, 0.58, snapK)
            spreadX = lerp(0.43, 0.09, snapK)
            hopY = lerp(0.16, 0.0, snapK)
            tailDroop = lerp(0.46, 0.0, snapK)
            tailLift = lerp(-0.14, 0.30, snapK)
            tailCurlSide = lerp(0.52, 0.0, snapK)
            swatFlash = k > 0.28 ? sin(((k - 0.28) / 0.72) * .pi) : 0
        } else if t < 0.80 {
            // Playful little rebound bounce
            let k = easeInOut((t - 0.56) / 0.24)
            rear = lerp(-0.45, 0.14, sin(k * .pi))
            pawY = 0.07 + sin(k * .pi) * 0.14
            pawZ = lerp(0.58, 0.34, k)
            spreadX = lerp(0.09, 0.15, k)
            hopY = sin(k * .pi) * 0.11
            tailDroop = 0
            tailLift = lerp(0.30, 0.06, k)
            tailCurlSide = 0
            swatFlash = max(0, 1.0 - k * 3.0) * 0.45
        } else {
            let k = easeInOut((t - 0.80) / 0.20)
            rear = 0
            pawY = 0.07
            pawZ = lerp(0.34, 0.28, k)
            spreadX = lerp(0.15, 0.135, k)
            hopY = 0
            tailDroop = 0
            tailLift = lerp(0.06, 0.0, k)
            tailCurlSide = 0
            swatFlash = 0
        }

        p.rootOffset.y = hopY
        p.pelvis.y += rear < 0 ? (-rear * 0.10) : (-rear * 0.06)
        p.spineMid.y += rear * 0.10
        p.chest.y += rear * 0.26
        p.chest.z += rear < 0 ? (-rear * 0.18) : (-rear * 0.10)
        p.neck.y += rear * 0.28
        p.neck.z += rear < 0 ? (-rear * 0.16) : (-rear * 0.08)
        p.head.y += rear * 0.27
        p.head.z += rear < 0 ? (-rear * 0.18) : (-rear * 0.06)
        p.headPitch = -0.18 * rear + (swatFlash * 0.14)

        p.flShoulder.y += rear * 0.22
        p.frShoulder.y += rear * 0.22
        p.flShoulder.z += rear < 0 ? (-rear * 0.14) : 0
        p.frShoulder.z += rear < 0 ? (-rear * 0.14) : 0
        p.flPaw = Vec3(spreadX, pawY, pawZ)
        p.frPaw = Vec3(-spreadX, pawY, pawZ)
        p.flElbow = legMid(root: p.flShoulder, paw: p.flPaw, forwardBend: 0.02, sideBias: 0.06)
        p.frElbow = legMid(root: p.frShoulder, paw: p.frPaw, forwardBend: 0.02, sideBias: -0.06)

        p.tail = CatPose.defaultTail(sway: sin(t * .pi * 3) * 0.10, lift: tailLift, droop: tailDroop, curlSide: tailCurlSide)
        p.fx.swatIntensity = swatFlash
        p.fx.swatSide = 2
        return p
    }

    // MARK: - 11b. Drag (clutches dragged item with extended front paws while hind legs scramble! video 00:10.5, 00:59.0, 01:07.5)

    private static func evalDrag(t: Double) -> CatPose {
        var p = CatPose.neutralStanding()
        let tau = .pi * 2.0
        let ang = t * tau

        // Play-bow pull/push silhouette: chest & head low focused on dragged item, rump & tail high!
        let pullPulse = sin(ang) * 0.035
        p.pelvis = Vec3(0.0, 0.44 + abs(sin(ang)) * 0.03, -0.34 + pullPulse)
        p.spineMid = Vec3(0.0, 0.34, -0.05 + pullPulse * 0.5)
        p.chest = Vec3(0.0, 0.25, 0.22)
        p.neck = Vec3(0.0, 0.33, 0.34)
        p.head = Vec3(0.0, 0.48, 0.42)
        p.headPitch = 0.14
        p.headRoll = sin(ang) * 0.045

        // Both front paws stretched forward clutching right onto the dragged dot (0, 0.06, 0.58)
        p.flShoulder = Vec3(0.115, 0.24, 0.23)
        p.flElbow = Vec3(0.11, 0.13, 0.41)
        p.flPaw = Vec3(0.095, 0.06, 0.58 + sin(ang) * 0.018)

        p.frShoulder = Vec3(-0.115, 0.24, 0.23)
        p.frElbow = Vec3(-0.11, 0.13, 0.41)
        p.frPaw = Vec3(-0.095, 0.06, 0.58 - sin(ang) * 0.018)

        // Forward-propelling hind legs: lifted during forward swing (-Z -> +Z), planted pushing backward (+Z -> -Z)!
        let blDz = -cos(ang) * 0.20
        let blDy = max(0, sin(ang)) * 0.11
        let brDz = -cos(ang + .pi) * 0.20
        let brDy = max(0, sin(ang + .pi)) * 0.11

        p.blHip = Vec3(0.15, 0.41, -0.33)
        p.blPaw = Vec3(0.15, 0.07 + blDy, -0.34 + blDz)
        p.blKnee = legMid(root: p.blHip, paw: p.blPaw, forwardBend: -0.05, sideBias: 0.02)

        p.brHip = Vec3(-0.15, 0.41, -0.33)
        p.brPaw = Vec3(-0.15, 0.07 + brDy, -0.34 + brDz)
        p.brKnee = legMid(root: p.brHip, paw: p.brPaw, forwardBend: -0.05, sideBias: -0.02)

        p.tail = CatPose.defaultTail(sway: sin(ang) * 0.20, lift: 0.22)
        p.expression = .neutral
        return p
    }

    // MARK: - 12. Spin and fall

    private static func evalFallenOnBack(wigglePhase: Double) -> CatPose {
        var p = CatPose.neutralStanding()
        // Lying horizontally on its back ON the ground, belly up, 4 paws kicking in the air (frame 01:18!)
        let wig = sin(wigglePhase * .pi * 6.0)
        p.pelvis = Vec3(0.0, 0.22, -0.34)
        p.spineMid = Vec3(0.0, 0.21, -0.02)
        p.chest = Vec3(0.0, 0.23, 0.26)
        p.neck = Vec3(0.0, 0.25, 0.40)
        p.head = Vec3(0.0, 0.29, 0.56)
        p.headPitch = -0.82
        p.headRoll = 0.14 * sin(wigglePhase * .pi * 3.0)

        // Ears flopped slightly back on the ground
        p.leftEarTip = Vec3(0.24, 0.42, -0.06)
        p.rightEarTip = Vec3(-0.24, 0.42, -0.06)

        // All 4 little legs sticking UP into the air wiggling!
        p.flShoulder = Vec3(0.14, 0.30, 0.24)
        p.flElbow = Vec3(0.18, 0.46, 0.26 + wig * 0.04)
        p.flPaw = Vec3(0.21, 0.62 + wig * 0.07, 0.24)

        p.frShoulder = Vec3(-0.14, 0.30, 0.24)
        p.frElbow = Vec3(-0.18, 0.46, 0.26 - wig * 0.04)
        p.frPaw = Vec3(-0.21, 0.62 - wig * 0.07, 0.24)

        p.blHip = Vec3(0.16, 0.28, -0.28)
        p.blKnee = Vec3(0.20, 0.44, -0.28 - wig * 0.04)
        p.blPaw = Vec3(0.22, 0.59 - wig * 0.06, -0.24)

        p.brHip = Vec3(-0.16, 0.28, -0.28)
        p.brKnee = Vec3(-0.20, 0.44, -0.28 + wig * 0.04)
        p.brPaw = Vec3(-0.22, 0.59 + wig * 0.06, -0.24)

        // Tail splayed flat out along ground behind pelvis
        var tail: [Vec3] = []
        for i in 0..<8 {
            let u = Double(i) / 7.0
            tail.append(Vec3(sin(u * .pi + wigglePhase * 5.0) * 0.10, 0.09 + (1 - u) * 0.08, -0.46 - u * 0.46))
        }
        p.tail = tail
        p.expression = .dizzy
        return p
    }

    private static func evalSpinAndFall(t: Double) -> CatPose {
        let stand = CatPose.neutralStanding()

        if t < 0.24 {
            // Rapid 360+ dizzy spin!
            var p = stand
            let k = easeInOut(t / 0.24)
            p.extraYaw = k * .pi * 2.25
            p.rootOffset.y = sin(k * .pi) * 0.18
            p.bodyRoll = sin(k * .pi) * 0.24
            p.flPaw.y += 0.14
            p.frPaw.y += 0.18
            p.blPaw.y += 0.12
            p.brPaw.y += 0.14
            p.expression = .dizzy
            p.fx.dizzyIntensity = k * 0.75
            p.fx.dizzyPhase = t * 2.8
            return p
        } else if t < 0.78 {
            // Tumble onto back ON the ground with 4 paws wiggling up + orbiting golden stars
            let u = (t - 0.24) / 0.54
            let fallIn = smoothstep(0.0, 0.22, u)
            let fallen = evalFallenOnBack(wigglePhase: u)
            var p = blend(stand, fallen, weight: fallIn)
            p.extraYaw = .pi * 2.25
            p.rootOffset.y = sin(fallIn * .pi) * 0.08
            p.expression = .dizzy
            p.fx.dizzyIntensity = 1.0
            p.fx.dizzyPhase = t * 3.2
            return p
        } else {
            // Spring back upright onto paws!
            let k = easeInOut((t - 0.78) / 0.22)
            let fallen = evalFallenOnBack(wigglePhase: 1.0)
            var p = blend(fallen, stand, weight: k)
            p.extraYaw = lerp(.pi * 2.25, .pi * 2.0, k)
            p.rootOffset.y = sin(k * .pi) * 0.16
            p.expression = k < 0.5 ? .dizzy : .neutral
            p.fx.dizzyIntensity = max(0, 1.0 - k * 1.4)
            p.fx.dizzyPhase = t * 3.2
            return p
        }
    }

    // MARK: - 13. Purr and turn

    private static func evalPurrAndTurn(t: Double) -> CatPose {
        var p = evalWalk(t: (t * 2.0).truncatingRemainder(dividingBy: 1.0))
        // Joyful full 360° purring twirl in place
        p.extraYaw = easeInOut(t) * .pi * 2.0
        p.rootOffset.y += abs(sin(t * .pi * 4)) * 0.04
        p.headRoll = sin(t * .pi * 4) * 0.10
        p.headPitch = -0.08
        p.expression = .happy
        p.tail = CatPose.defaultTail(sway: sin(t * .pi * 6) * 0.24, lift: 0.16)

        let env = smoothstep(0.0, 0.12, t) * (1.0 - smoothstep(0.84, 1.0, t))
        p.fx.purrIntensity = env
        p.fx.purrPhase = t
        return p
    }

    // MARK: - 14. Stretch

    private static func evalStretchPeak() -> CatPose {
        var p = CatPose.neutralStanding()
        // Iconic feline play-bow front stretch: chest & front paws low, rump & tail high!
        p.pelvis = Vec3(0.0, 0.48, -0.36)
        p.spineMid = Vec3(0.0, 0.34, -0.06)
        p.chest = Vec3(0.0, 0.21, 0.24)
        p.neck = Vec3(0.0, 0.29, 0.38)
        p.head = Vec3(0.0, 0.42, 0.48)
        p.headPitch = -0.22

        p.flShoulder = Vec3(0.12, 0.20, 0.24)
        p.flElbow = Vec3(0.12, 0.11, 0.42)
        p.flPaw = Vec3(0.11, 0.06, 0.62)

        p.frShoulder = Vec3(-0.12, 0.20, 0.24)
        p.frElbow = Vec3(-0.12, 0.11, 0.42)
        p.frPaw = Vec3(-0.11, 0.06, 0.62)

        p.blHip = Vec3(0.15, 0.44, -0.34)
        p.blKnee = Vec3(0.16, 0.24, -0.40)
        p.blPaw = Vec3(0.14, 0.07, -0.34)

        p.brHip = Vec3(-0.15, 0.44, -0.34)
        p.brKnee = Vec3(-0.16, 0.24, -0.40)
        p.brPaw = Vec3(-0.14, 0.07, -0.34)

        p.tail = CatPose.defaultTail(sway: 0.06, lift: 0.26)
        p.expression = .sleepy
        return p
    }

    private static func evalStretch(t: Double) -> CatPose {
        let stand = CatPose.neutralStanding()
        let peak = evalStretchPeak()
        let holdWeight: Double
        if t < 0.28 {
            holdWeight = easeInOut(t / 0.28)
        } else if t < 0.70 {
            holdWeight = 1.0
        } else {
            holdWeight = 1.0 - easeInOut((t - 0.70) / 0.30)
        }
        var p = blend(stand, peak, weight: holdWeight)
        // Subtle satisfied quiver at peak stretch
        if holdWeight > 0.8 {
            p.tail = CatPose.defaultTail(sway: sin(t * .pi * 8) * 0.06, lift: 0.26)
        }
        p.expression = holdWeight > 0.35 ? .sleepy : .neutral
        return p
    }

    // MARK: - 15. Meow

    private static func evalMeow(t: Double) -> CatPose {
        var p = CatPose.neutralStanding()
        // Springy vocalization curve
        let env = smoothstep(0.06, 0.20, t) * (1.0 - smoothstep(0.76, 0.94, t))
        let bounce = sin(smoothstep(0.06, 0.34, t) * .pi) * 0.06

        p.chest.y += env * 0.045 + bounce * 0.5
        p.neck.y += env * 0.055
        p.head.y += env * 0.065 + bounce
        p.head.z += env * 0.03
        p.headPitch = -0.22 * env // tilts chin up proudly to meow
        p.headRoll = sin(t * .pi * 2) * 0.05 * env

        // Perky upright tail with excited tip wiggle
        p.tail = CatPose.defaultTail(sway: sin(t * .pi * 4) * 0.14 * env, lift: 0.18 * env)

        p.mouthOpen = env * (0.85 + 0.15 * sin(t * .pi * 6))
        p.expression = env > 0.20 ? .meow : .neutral

        // MEOW! speech bubble spring pop-in
        let popIn = smoothstep(0.08, 0.22, t)
        let popOut = 1.0 - smoothstep(0.78, 0.96, t)
        p.fx.meowBubbleAlpha = popIn * popOut
        p.fx.meowBubbleScale = 0.78 + 0.22 * popIn + sin(popIn * .pi) * 0.08
        return p
    }

    // MARK: - 16. Roll (3-stage plump 3D spherical somersault matching catcursor.space & video 00:28.2-00:31.1!)

    /// Evaluates the continuous 3-stage 3D roll:
    /// - `curl == 0`: standing / playful uncurl landing stance (with horizontal tail flick when `landingBounce > 0`)
    /// - `curl == 0.45`: diving somersault tuck (head dips, back arches, tail sweeps flat over back — `site_obs_6_scroll_0`)
    /// - `curl == 1.0`: plump compact 3D sphere rotating smoothly by `angle` radians around local X (`bodyPitch`)
    public static func evaluateRoll(angle: Double, curl rawCurl: Double, landingBounce: Double = 0) -> CatPose {
        let curl = min(max(rawCurl, 0.0), 1.0)
        let ball = evalCurledBallPose(spin: angle)

        if curl >= 0.995 {
            return ball
        }

        // Base upright pose (with playful horizontal tail-flick landing when uncurling — video 00:29.375!)
        var base = CatPose.neutralStanding()
        if landingBounce > 0.01 {
            let b = sin(min(1.0, landingBounce) * .pi)
            base.rootOffset.y = -0.03 * b
            base.chest.y -= 0.04 * b
            base.pelvis.y -= 0.02 * b
            base.flPaw.z += 0.08 * b
            base.frPaw.z += 0.08 * b
            base.blPaw.z -= 0.08 * b
            base.brPaw.z -= 0.08 * b
            // Iconic horizontal trailing tail flick right after unrolling!
            base.tail = CatPose.defaultTail(sway: 0, lift: -0.32 * b, droop: 0.55 * b)
        }

        // Mid-transition dive-tuck pose (head diving down, back arched, tail sweeping flat — site_obs_6_scroll_0!)
        var dive = CatPose.neutralStanding()
        dive.pelvis = Vec3(0, 0.34, -0.22)
        dive.spineMid = Vec3(0, 0.45, -0.04)
        dive.chest = Vec3(0, 0.34, 0.16)
        dive.neck = Vec3(0, 0.31, 0.24)
        dive.head = Vec3(0, 0.33, 0.30)
        dive.headPitch = 0.48
        dive.flPaw = Vec3(0.10, 0.12, 0.18)
        dive.frPaw = Vec3(-0.10, 0.12, 0.18)
        dive.blPaw = Vec3(0.12, 0.10, -0.18)
        dive.brPaw = Vec3(-0.12, 0.10, -0.18)
        dive.tail = CatPose.defaultTail(sway: 0, lift: -0.22, droop: 0.58)
        dive.bodyPitch = angle * 0.45

        if curl < 0.5 {
            return blend(base, dive, weight: easeInOut(curl * 2.0))
        } else {
            return blend(dive, ball, weight: easeInOut((curl - 0.5) * 2.0))
        }
    }

    private static func evalCurledBallPose(spin: Double) -> CatPose {
        var p = CatPose.neutralStanding()

        // Tight, super-plump 3D sphere centered cleanly around pivot (0, 0.36, 0)
        // Eliminates lumpy multi-bump silhouette so back-facing phases read as a clean round ball!
        p.pelvis = Vec3(0.0, 0.33, -0.09)
        p.spineMid = Vec3(0.0, 0.41, -0.04)
        p.chest = Vec3(0.0, 0.36, 0.04)
        p.neck = Vec3(0.0, 0.36, 0.06)
        p.head = Vec3(0.0, 0.39, 0.09)
        p.headPitch = 0.20

        // Cute compact pointed ears sitting cleanly on top of the round sphere
        p.leftEarBase = Vec3(0.15, 0.16, -0.01)
        p.leftEarTip = Vec3(0.18, 0.40, -0.01)
        p.rightEarBase = Vec3(-0.15, 0.16, -0.01)
        p.rightEarTip = Vec3(-0.18, 0.40, -0.01)

        // All 4 limbs tucked COMPLETELY inside the compact furball radius
        p.flShoulder = Vec3(0.07, 0.31, 0.04)
        p.flElbow = Vec3(0.06, 0.27, 0.06)
        p.flPaw = Vec3(0.05, 0.26, 0.04)

        p.frShoulder = Vec3(-0.07, 0.31, 0.04)
        p.frElbow = Vec3(-0.06, 0.27, 0.06)
        p.frPaw = Vec3(-0.05, 0.26, 0.04)

        p.blHip = Vec3(0.07, 0.30, -0.06)
        p.blKnee = Vec3(0.06, 0.27, -0.05)
        p.blPaw = Vec3(0.05, 0.26, -0.02)

        p.brHip = Vec3(-0.07, 0.30, -0.06)
        p.brKnee = Vec3(-0.06, 0.27, -0.05)
        p.brPaw = Vec3(-0.05, 0.26, -0.02)

        // Tail wrapped tightly hugging the rounded back contour
        var tail: [Vec3] = []
        for i in 0..<8 {
            let u = Double(i) / 7.0
            let theta = -0.25 + u * 2.15
            let r = 0.24
            let ty = 0.36 + sin(theta) * r
            let tz = -0.03 - cos(theta) * r
            let tx = sin(u * .pi) * 0.06
            tail.append(Vec3(tx, ty, tz))
        }
        p.tail = tail

        // True 3D pitch somersault + subtle rhythmic roll cushion
        p.bodyPitch = spin
        p.rootOffset.y = 0.01 + abs(sin(spin)) * 0.025
        p.expression = .neutral
        p.fx.rollTuck = 0.0
        p.fx.rollSpinAngle = spin
        return p
    }

    private static func evalRoll(t: Double) -> CatPose {
        evalCurledBallPose(spin: t * .pi * 2.0)
    }
}
