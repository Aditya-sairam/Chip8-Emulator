#![allow(dead_code)]
use chip8_core::*;

/// A fresh machine with `rom` loaded at 0x200.
pub fn machine(rom: &[u8]) -> Chip8 {
    let mut c = Chip8::new();
    c.load_rom(rom).expect("rom should fit in memory");
    c
}

/// Run `n` steps, panicking with the step number if one fails.
pub fn run_steps(c: &mut Chip8, n: usize) {
    for k in 0..n {
        c.step()
            .unwrap_or_else(|e| panic!("step {} failed with {:?}", k + 1, e));
    }
}

/// Load a single opcode at 0x200, apply `setup` to the machine, run one step, return the machine.
pub fn exec_op(op: u16, setup: impl FnOnce(&mut Chip8)) -> Chip8 {
    let mut c = machine(&op.to_be_bytes());
    setup(&mut c);
    c.step()
        .unwrap_or_else(|e| panic!("opcode {:04X} failed with {:?}", op, e));
    c
}

/// All lit pixels as (x, y), ordered row by row, left to right.
pub fn lit(c: &Chip8) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if c.display[y * WIDTH + x] {
                out.push((x, y));
            }
        }
    }
    out
}

/// ASCII art ('#' = lit) turned into pixel coordinates, placed with its top-left at (ox, oy).
pub fn art(rows: &[&str], ox: usize, oy: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (dy, row) in rows.iter().enumerate() {
        for (dx, ch) in row.chars().enumerate() {
            if ch == '#' {
                out.push((ox + dx, oy + dy));
            }
        }
    }
    out
}
