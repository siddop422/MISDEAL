# MISDEAL v0.3.0

## Fixes
- Replaced hand-estimated mouse mapping with the active Camera2D's screen-to-world transform.
- Moved mouse conversion after camera setup so cursor, hover, and click coordinates share one exact viewport transform.
- Corrected the hand-card click rectangle to match the rendered 90×126 card bounds and the 16px selected-card lift.
- Made the Card Counting shop button's hover/disabled appearance match its actual purchase availability.

## New mechanics
- Fever meter: playing hands charges the meter up to three times; press F to arm a double-score next hand.
- Card Counting: buy up to three permanent +1 Mult upgrades in the between-blind shop, with a rising price.
- Animated title screen: cards float independently instead of remaining static.
- Updated the how-to-play screen and README with the new controls and mechanics.

## Build
Windows x64 executable and ZIP package are attached.
