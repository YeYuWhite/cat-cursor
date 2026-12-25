import Foundation
import AVFoundation
import CatCursorCore

/// Procedural AVAudioEngine synthesizer for feline meows, purrs, paw taps, rolls, and chimes.
/// Zero external audio dependencies; generates expressive formant-filtered buffers on the fly.
@MainActor
public final class SoundEngine {
    public var enabled: Bool = true
    public var masterVolume: Float = 0.65 {
        didSet {
            engine.mainMixerNode.outputVolume = min(max(masterVolume, 0), 1)
        }
    }

    private let engine = AVAudioEngine()
    private var players: [AVAudioPlayerNode] = []
    private var nextPlayerIndex = 0
    private let sampleRate: Double = 44_100
    private lazy var format = AVAudioFormat(standardFormatWithSampleRate: sampleRate, channels: 1)!
    private var isEngineStarted = false

    public init() {
        let playerCount = 5
        for _ in 0..<playerCount {
            let node = AVAudioPlayerNode()
            engine.attach(node)
            engine.connect(node, to: engine.mainMixerNode, format: format)
            players.append(node)
        }
        engine.mainMixerNode.outputVolume = masterVolume
    }

    public func play(_ cue: CatSoundCue) {
        guard enabled, masterVolume > 0.01 else { return }
        ensureStarted()
        guard isEngineStarted else { return }

        let buffer: AVAudioPCMBuffer
        switch cue {
        case .meow(let pitch):
            buffer = synthesizeMeow(pitchScale: Double(pitch))
        case .purr:
            buffer = synthesizePurr()
        case .pawTap(let intensity):
            buffer = synthesizePawTap(intensity: Double(intensity))
        case .spinDizzy:
            buffer = synthesizeSpinDizzy()
        case .rollWhoosh:
            buffer = synthesizeRollWhoosh()
        case .wakeStretch:
            buffer = synthesizeWakeTrill()
        }

        let player = players[nextPlayerIndex]
        nextPlayerIndex = (nextPlayerIndex + 1) % players.count
        player.stop()
        player.scheduleBuffer(buffer, at: nil, options: [], completionHandler: nil)
        player.play()
    }

    public func stopAll() {
        for p in players { p.stop() }
        if isEngineStarted {
            engine.stop()
            isEngineStarted = false
        }
    }

    private func ensureStarted() {
        if engine.isRunning {
            isEngineStarted = true
            return
        }
        do {
            try engine.start()
            isEngineStarted = true
        } catch {
            isEngineStarted = false
        }
    }

    // MARK: - Formant & Procedural Synthesis

    private func makeBuffer(duration: Double, render: (UnsafeMutablePointer<Float>, Int) -> Void) -> AVAudioPCMBuffer {
        let frameCount = max(1, Int(duration * sampleRate))
        let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(frameCount))!
        buffer.frameLength = AVAudioFrameCount(frameCount)
        if let channel = buffer.floatChannelData?[0] {
            render(channel, frameCount)
        }
        return buffer
    }

    /// Dual-formant sweeping feline "meow" vocalization.
    private func synthesizeMeow(pitchScale: Double) -> AVAudioPCMBuffer {
        let duration = 0.42
        let pScale = min(max(pitchScale, 0.72), 1.38)

        return makeBuffer(duration: duration) { out, count in
            var phase = 0.0
            // 2 second-order resonant bandpass filters (Formant 1 & Formant 2)
            var y1a = 0.0, y2a = 0.0
            var y1b = 0.0, y2b = 0.0
            var lp = 0.0

            for i in 0..<count {
                let u = Double(i) / Double(count)

                // Pitch contour: gentle rise ("me-") -> peak ("-a-") -> soft fall ("-ow")
                let f0Base: Double
                if u < 0.30 {
                    let k = u / 0.30
                    f0Base = 510.0 + 230.0 * sin(k * .pi * 0.5)
                } else {
                    let k = (u - 0.30) / 0.70
                    f0Base = 740.0 - 290.0 * pow(k, 1.25)
                }
                let vibrato = 1.0 + 0.015 * sin(u * .pi * 10.0)
                let f0 = f0Base * pScale * vibrato

                phase += f0 / sampleRate
                if phase >= 1.0 { phase -= 1.0 }

                // Warm glottal pulse (bandlimited-like soft saw + fundamental boost)
                let saw = (2.0 * phase - 1.0)
                let glottal = 0.55 * sin(phase * .pi * 2.0) + 0.35 * saw + 0.12 * sin(phase * .pi * 4.0)

                // Vowel formant trajectory ("m" closed -> "e/a" open -> "o/w" rounded)
                let f1 = (u < 0.45 ? (620.0 + (u / 0.45) * 440.0) : (1060.0 - ((u - 0.45) / 0.55) * 520.0)) * (0.9 + 0.1 * pScale)
                let f2 = (u < 0.40 ? (1750.0 + (u / 0.40) * 680.0) : (2430.0 - ((u - 0.40) / 0.60) * 1150.0)) * (0.9 + 0.1 * pScale)

                let r1 = exp(-.pi * 150.0 / sampleRate)
                let c1 = 2.0 * r1 * cos(2.0 * .pi * f1 / sampleRate)
                let out1 = (1.0 - r1) * glottal + c1 * y1a - (r1 * r1) * y2a
                y2a = y1a; y1a = out1

                let r2 = exp(-.pi * 220.0 / sampleRate)
                let c2 = 2.0 * r2 * cos(2.0 * .pi * f2 / sampleRate)
                let out2 = (1.0 - r2) * glottal + c2 * y1b - (r2 * r2) * y2b
                y2b = y1b; y1b = out2

                // Soft amplitude envelope
                let attack = min(1.0, u / 0.08)
                let release = u > 0.72 ? max(0.0, 1.0 - (u - 0.72) / 0.28) : 1.0
                let env = pow(attack, 0.8) * pow(release, 1.4)

                let raw = (out1 * 0.72 + out2 * 0.38) * env
                lp += 0.35 * (raw - lp)
                out[i] = Float(tanh(lp * 2.1) * 0.42)
            }
        }
    }

    /// Cozy 26 Hz feline purr rumble.
    private func synthesizePurr() -> AVAudioPCMBuffer {
        let duration = 1.05
        return makeBuffer(duration: duration) { out, count in
            var noiseLP = 0.0
            var seed: UInt64 = 0xC47C0FFEE
            for i in 0..<count {
                let t = Double(i) / sampleRate
                let u = Double(i) / Double(count)

                let purrPulse = 0.55 + 0.45 * sin(2.0 * .pi * 26.5 * t)
                let breathCycle = 0.65 + 0.35 * sin(2.0 * .pi * 1.45 * t)

                // LCG soft noise for warm velvety purr grain
                seed = seed &* 6364136223846793005 &+ 1
                let white = (Double((seed >> 33) & 0xFFFF) / 32768.0) - 1.0
                noiseLP += 0.035 * (white - noiseLP)

                let bodyTone = sin(2.0 * .pi * 53.0 * t) * 0.45
                    + sin(2.0 * .pi * 106.0 * t) * 0.28
                    + sin(2.0 * .pi * 159.0 * t) * 0.14

                let env = sin(min(1.0, u / 0.14) * .pi * 0.5) * sin(min(1.0, (1.0 - u) / 0.22) * .pi * 0.5)
                let sample = (bodyTone + noiseLP * 0.75) * purrPulse * breathCycle * env
                out[i] = Float(sample * 0.34)
            }
        }
    }

    /// Soft muted paw swat thump on click.
    private func synthesizePawTap(intensity: Double) -> AVAudioPCMBuffer {
        let duration = 0.065
        let gain = min(max(intensity, 0.3), 1.0)
        return makeBuffer(duration: duration) { out, count in
            var seed: UInt64 = 0x51A7BEEF
            var lp = 0.0
            var phase = 0.0
            for i in 0..<count {
                let u = Double(i) / Double(count)
                let freq = 220.0 - 125.0 * u
                phase += freq / sampleRate
                let thump = sin(phase * .pi * 2.0)

                seed = seed &* 2862933555777941757 &+ 3037000493
                let white = (Double((seed >> 33) & 0xFFFF) / 32768.0) - 1.0
                lp += 0.18 * (white - lp)

                let env = exp(-u * 6.5) * min(1.0, u / 0.05)
                out[i] = Float((thump * 0.65 + lp * 0.45) * env * 0.28 * gain)
            }
        }
    }

    /// Playful swirling dizzy chime for `Spin and fall`.
    private func synthesizeSpinDizzy() -> AVAudioPCMBuffer {
        let duration = 0.58
        return makeBuffer(duration: duration) { out, count in
            var phase = 0.0
            for i in 0..<count {
                let u = Double(i) / Double(count)
                let wobble = sin(u * .pi * 10.0) * 110.0
                let freq = (760.0 - 300.0 * u) + wobble
                phase += freq / sampleRate
                let env = min(1.0, u / 0.06) * pow(1.0 - u, 1.35)
                let tone = sin(phase * .pi * 2.0) * 0.7 + sin(phase * .pi * 4.0) * 0.22
                out[i] = Float(tone * env * 0.24)
            }
        }
    }

    /// Gentle rolling swoosh for `Roll` on scroll.
    private func synthesizeRollWhoosh() -> AVAudioPCMBuffer {
        let duration = 0.18
        return makeBuffer(duration: duration) { out, count in
            var seed: UInt64 = 0x9011CAFE
            var lp = 0.0
            var prev = 0.0
            for i in 0..<count {
                let u = Double(i) / Double(count)
                seed = seed &* 6364136223846793005 &+ 1442695040888963407
                let white = (Double((seed >> 33) & 0xFFFF) / 32768.0) - 1.0
                let cutoff = 0.05 + 0.16 * sin(u * .pi)
                lp += cutoff * (white - lp)
                let hp = lp - prev * 0.82
                prev = lp
                let env = sin(u * .pi)
                out[i] = Float(hp * env * 0.28)
            }
        }
    }

    /// Tiny upward feline "mrrp" chirp on waking up.
    private func synthesizeWakeTrill() -> AVAudioPCMBuffer {
        let duration = 0.20
        return makeBuffer(duration: duration) { out, count in
            var phase = 0.0
            for i in 0..<count {
                let t = Double(i) / sampleRate
                let u = Double(i) / Double(count)
                let freq = 420.0 + 270.0 * pow(u, 0.85) + 18.0 * sin(2.0 * .pi * 32.0 * t)
                phase += freq / sampleRate
                let env = sin(u * .pi) * (0.75 + 0.25 * sin(2.0 * .pi * 28.0 * t))
                let tone = sin(phase * .pi * 2.0) * 0.75 + sin(phase * .pi * 4.0) * 0.20
                out[i] = Float(tone * env * 0.22)
            }
        }
    }
}
