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
| `00E0` | Clear Display | Implemented |
| `1NNN` | Jump to 0xNNN in memory | Implemented |
| `00EE` | Return from subroutine | Implemented |
| `2NNN` | Enter subroutine | Implemented |
| `3XNN` | skip if VX == NN | Implemented |
| `4XNN` | skip if VX != NN | Implemented |
| `5XY0` | skip if VX == VY | Implemented |
| `9XY0` | skip if VX != VY | Implemented |
| `6XNN` | Set register VX to 0xNN | Implemented |
| `7XNN` | Add 0xNN to VX | Implemented |
| `ANNN` | Set index register to 0xNNN | Implemented |
| `DXYN` | Display / draw | Implemented |

## Resources I Used

- [Great CHIP-8 guide by Tvil](https://tobiasvl.github.io/blog/write-a-chip-8-emulator/)
- [CHIP-8 spec from Columbia University](https://www.cs.columbia.edu/~sedwards/classes/2016/4840-spring/designs/Chip8.pdf)

## AI Disclosure

AI was used to help with debugging some parts of the code.
It was not used for code generation
