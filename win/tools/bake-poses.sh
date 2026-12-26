#!/usr/bin/env bash
# Maintainer only: no Swift runtime/build tools required for Windows.
set -euo pipefail
cd "$(dirname "$0")/../.."
d="$(mktemp -d)"
trap 'rm -rf "$d"' EXIT
sed 's/private static func packPose/public static func exportChannels/;s/CatAnimations.packPose/CatAnimations.exportChannels/g' Sources/CatCursorCore/Core/CatAnimations.swift > "$d/Anim.swift"
sed '/import CoreGraphics/d' Sources/CatCursorCore/Core/CatTypes.swift > "$d/Types.swift"
sed '/import CoreGraphics/d' Sources/CatCursorCore/Core/CatSkeleton.swift > "$d/Skel.swift"
swiftc -O "$d/Types.swift" "$d/Skel.swift" "$d/Anim.swift" win/tools/authoring/main.swift -o "$d/poses"
mkdir -p win/assets
"$d/poses" win/assets/poses.bin
