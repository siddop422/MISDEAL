# MISDEAL v0.2.0

## Changes
- Fixed the inverted game view by correcting the 2D camera Y scale.
- Reworked interface text into a crisp custom 5×7 bitmap font.
- Added pixel-art card faces, patterned card backs, poker chips, and an original dealer mascot.
- Added THE HOUSEBOT, a competitive computer rival with its own shuffled deck, hand, discard pile, remaining turns, and score.
- The rival evaluates all five-card combinations available in its eight-card hand and selects its strongest play.
- Added a head-to-head blind race; the Housebot can beat the player to the target and win the blind.
- Increased rival scoring pressure gradually across Antes.
- Fixed the pixel-card pattern tile's Rust float type so the Windows build compiles cleanly.

## Build
Windows x64 executable and ZIP package are attached to this release.
