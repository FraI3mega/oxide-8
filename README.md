# oxide-8

![](assets/hero.png)

A CHIP-8 emulator written in rust.

## How to Try It

Before you download the program, you need to prepare a `program.ch8` file containing the code you want to emulate.
You can download an example one from the `roms` directory.
Once you have the binary, you just run it in a directory with the `program.ch8` file.

### 1. Use Nix

```sh
nix run github:FraI3mega/oxide-8
```

### 2. Download Build from Releases

Head on over to [Releases](https://github.com/FraI3mega/oxide-8/releases) and download the correct release for your version.

### 3. Build It Yourself

You need a nightly version of Rust to build this project.
Also, if you're on Linux you need the `mold` linker

```sh
git clone https://github.com/FraI3mega/oxide-8.git
cd oxide-8/
cargo run
```

## Instruction List

| Instruction | Description | Status |
| --------------- | --------------- | --------------- |
| `00E0` | Clear Display | v0.1 |
| `1nnn` | Jump to 0xnnn in memory | v0.1 |
| `00EE` | Return from subroutine | v0.1 |
| `2nnn` | Enter subroutine at 0xnnn | v0.1 |
| `3xnn` | Skip if Vx == nn | v0.1 |
| `4xnn` | Skip if Vx != nn | v0.1 |
| `5xy0` | Skip if Vx == Vy | v0.1 |
| `9xy0` | Skip if Vx != Vy | v0.1 |
| `6xnn` | Set register Vx to 0xnn | v0.1 |
| `7xnn` | Add 0xnn to Vx | v0.1 |
| `Annn` | Set index register to 0xnnn | v0.1 |
| `Dxyn` | Display / draw | v0.1 |
| `8xy0` | Set Vx = Vy | v0.2 |
| `8xy1` | Set Vx = Vx \| Vy | v0.2 |
| `8xy2` | Set Vx = Vx & Vy | v0.2 |
| `8xy3` | Set Vx = Vx ^ Vy | v0.2 |
| `8xy4` | Set Vx = Vx + Vy, sets VF on overflow | v0.2 |
| `8xy5` | Set Vx = Vx -  Vy, sets VF 0 on underflow | v0.2 |
| `8xy6` | Set Vx = Vx >> 1 , sets VF to bit shifted out | v0.2 |
| `8xy7` | Set Vx = Vy -  Vx, sets VF 0 on underflow | v0.2 |
| `8xyE` | Set Vx = Vx << 1, sets VF to bit shifted out | v0.2 |
| `Bnnn/Bxnn` | Jumps to nnn + V0 or nn + Vx depening on config | v0.2 |
| `Cxnn` | Sets Vx to a random u8 & nn | v0.2 |
| `Fx07` | Set Vx = delay_timer | v0.2 |
| `Fx15` | Set delay_timer = Vx | v0.2 |
| `Fx18` | Set sound_timer = Vx | v0.2 |
| `Fx1E` | Add Vx to index | v0.2 |

## To-Do

- [ ] Move UI to Ratatui
- [ ] Implement Sound
- [ ] Make a debugger-style interface
- [ ] Implement keys

## Resources I Used

- [Great CHIP-8 guide by Tvil](https://tobiasvl.github.io/blog/write-a-chip-8-emulator/)
- [CHIP-8 spec from Columbia University](https://www.cs.columbia.edu/~sedwards/classes/2016/4840-spring/designs/Chip8.pdf)
- [Chip8 Test Suite](https://github.com/Timendus/chip8-test-suite)

## AI Disclosure

AI was used to help with debugging some parts of the code.
It was not used for code generation
