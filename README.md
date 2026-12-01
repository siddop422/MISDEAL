# MISDEAL

**MISDEAL** is an original offline pixel-art poker roguelike. Build a scoring engine with Jokers, survive escalating Antes, and beat the rival computer player **THE HOUSEBOT** to each blind target.

## Game loop

- Every Ante contains a Small Blind, Big Blind, and Boss Blind.
- Select up to five cards from your eight-card hand and play poker combinations.
- Chips × Multiplier = score. Jokers add permanent scoring effects for the run.
- Clear the blind before THE HOUSEBOT does. The rival chooses the highest-scoring five-card combination from its own hand and gets more dangerous as the Antes rise.
- Spend cash between blinds on Jokers, rerolls, or selling unwanted Jokers.
- Beat all eight Antes to win the run.

## Features

- Original bitmap 5×7 pixel font and crisp block-built card artwork.
- Custom pixel-art dealer mascot, patterned card backs, poker chips, and neon felt table.
- Eight Jokers with different scoring effects.
- Five rotating Boss Blind rules.
- Head-to-head rival AI with its own deck, draw pile, discard pile, hands, score, and turn history.
- Keyboard and mouse controls; no external assets or runtime network connection.

## Controls

- Mouse: select cards and use buttons.
- 1–8: toggle cards in your hand.
- Space / Enter: play selected cards.
- Backspace: discard selected cards.
- R: sort your hand.
- Esc: pause during a blind.

## Build from source

Install Rust, then run:

```sh
cargo run --release
```

## Windows build

GitHub Actions builds a 64-bit Windows executable on pushes to `main`. It uploads the EXE and ZIP as workflow artifacts. Releases are published to the GitHub Releases page.

## Credits

Original game design, code-generated pixel art, and implementation: Sidd / MISDEAL.

MISDEAL is an independent poker roguelike inspired by the broader poker-roguelike genre. It is not affiliated with or a copy of Balatro.
