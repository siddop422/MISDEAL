# MISDEAL

A punchy, original pixel-art poker roguelike. Build and play on Windows, or run the source with Cargo on any platform supported by Macroquad.

## Play

- Start a run and clear Small Blind, Big Blind, and Boss Blind in each Ante.
- Select up to five cards, play poker hands, and beat each blind's target score.
- Manage limited hands and discards, then spend cash in the shop on Jokers that change your scoring engine.
- Survive eight Antes to win. Each boss has a special rule.

## Controls

- Mouse: select cards and use buttons.
- 1–8: toggle cards in hand.
- Space / Enter: play selected cards.
- Backspace: discard selected cards.
- R: sort hand.
- H: open help from the menu.
- Esc: return to the menu from screens where available.

## Current release

Version: `v0.1.0`.

## Build from source

```sh
cargo run --release
```

## Windows build

GitHub Actions builds `MISDEAL.exe` on pushes to `main` and pull requests. Push a tag such as `v1.0.0` to create a GitHub Release with the executable and a ZIP package.

All visuals are drawn by the game itself. No online assets, account, or network connection are required at runtime.

## Credits

Original game design, code-generated pixel art, and implementation: Sidd / MISDEAL.

Inspired by the poker-roguelike genre. MISDEAL is an independent project and is not affiliated with or a copy of Balatro.
