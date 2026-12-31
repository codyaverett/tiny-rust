# 46-tiny-chip8

A CHIP-8 emulator in a tiny `no_std` + libc binary: 35 opcodes, 4 KB of RAM,
16 registers, a 64x32 framebuffer drawn with Unicode half-blocks, and 60 Hz
delay and sound timers.

## What you learn

- **Fetch, decode, execute** -- each two-byte big-endian opcode is split into
  `X`, `Y`, `N`, `NN` and `NNN` fields and dispatched with one `match`.
- **CHIP-8 internals** -- 4 KB RAM with the font at `0x50`, ROM loaded at
  `0x200`, a 16-entry call stack, `DXYN` sprite XOR drawing with wrap-around and
  collision detection in `VF`, and `FX0A` blocking key reads.
- **Raw terminal control** -- `termios` turns off canonical mode and echo,
  `poll` waits for keys without busy-looping, and ANSI escapes plus UTF-8
  half-block glyphs (`▀`, `▄`, `█`) render 64x32 pixels in 16 terminal rows.
- **Timing** -- a monotonic clock paces 10 instructions per 60 Hz frame and
  decrements the delay and sound timers once per frame.

## Build and run

```sh
cargo build --release
./target/release/tiny-chip8 path/to/game.ch8
```

ROMs up to 3584 bytes load at `0x200`. Press **Esc** or **Ctrl-C** to quit;
the terminal is restored on exit.

CHIP-8 keypad layout on a QWERTY keyboard:

```
1 2 3 4      ->      1 2 3 C
Q W E R      ->      4 5 6 D
A S D F      ->      7 8 9 E
Z X C V      ->      A 0 B F
```

## What it runs

Any classic CHIP-8 ROM that fits in 3584 bytes and uses the standard 35
opcodes (for example IBM Logo, Space Invaders, Tetris, or the Timendus
`chip8-test-suite` opcode tests). The sound timer is emulated as a 60 Hz
countdown but no audio is played.

## Measured size

`target/release/tiny-chip8` is 8,648 bytes (8.4 KiB).

## Related

Previous in the workspace: [40-tiny-kafka-cluster](../40-tiny-kafka-cluster/) ·
Next in the Emulate the Classics series: `tiny-6502` (planned)
