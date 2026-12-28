# oxide-8

A CHIP-8 emulator written in rust.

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
