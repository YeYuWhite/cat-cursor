# Cat Cursor for macOS

Native macOS desktop companion and cursor experience inspired by **Cat cursor**, written from scratch in pure Swift (`AppKit`, `SwiftUI`, `CoreGraphics`, `CoreAudio`, `AVAudioEngine`) with zero third-party dependencies.

## Features

- **Procedural 3D Articulated Cat Rig**: Elevated 3/4 projection, 360° shortest-path smooth turning, unified die-cut white sticker outline, and crisp Retina vector rendering.
- **16 Procedural Animations**: `Idle`, `Walk`, `Run`, `Sit`, `Loading`, `Lie down`, `Sleep`, `Wake up`, `Left paw`, `Right paw`, `Both paws`, `Spin and fall`, `Purr and turn`, `Stretch`, `Meow`, and `Roll`.
- **Real-Time Desktop Reactions**:
  - Follows your cursor smoothly across multiple displays, Spaces, and fullscreen apps (`On cursor` or `Companion` offset + optional hotspot dot).
  - Left, right, and middle clicks trigger paw swats.
  - Scrolling curls the cat into a rolling furball.
  - Gentle back-and-forth wiggling triggers **Purr and turn** with vibration arcs and rising golden hearts; vigorous shaking triggers **Spin and fall** with orbiting dizzy stars.
  - Changing macOS system volume (keyboard volume keys, Control Center, or mute) triggers a live **MEOW!** comic bubble and pitch-scaled vocalization via `CoreAudio`.
  - Leaving the pointer idle progresses naturally through `Sit` → `Stretch` → `Lie down` → `Sleep` (`Zzz`) and wakes smoothly on movement.
- **Coats & Sizing**: Black (amber ring eyes), Orange Tabby, Tuxedo, Snow, and Gray Tabby, plus `60%–160%` size scaling.
- **Procedural Audio (`AVAudioEngine`)**: Synthesized formant meow, low-frequency purr, velvet paw taps, roll whoosh, wake trill, and dizzy chime — toggleable and volume-adjustable.
- **Menu Bar Control & Mechanism Inspector**:
  - Lives unobtrusively in the macOS Menu Bar (`⌘⌥P` to pause/resume anytime).
  - Built-in **Mechanism & Sprites** window with 16-clip selector, 8-direction compass + drag-to-orbit, frame-by-frame scrubber, playback speed (`0.25x` / `0.5x` / `1x`), `Show bones` 3D skeleton overlay, full Sprite Sheet viewer, and a cursor-hidden yarn-ball Playground.

## Build & Run

Requires macOS 14+ and Xcode Command Line Tools (`Swift 6`).

```bash
# Run unit tests
swift test

# Build release binary and package build/CatCursor.app
./scripts/build-app.sh

# Launch the Menu Bar app
open build/CatCursor.app
```

## Permissions Note

- Cursor tracking, shake detection, idle sleep, and macOS volume meow work out of the box without extra permissions.
- For global click/scroll reactions across all third-party apps, macOS may ask for **Accessibility** access (`System Settings → Privacy & Security → Accessibility`), which can be opened directly from the Menu Bar popover.
