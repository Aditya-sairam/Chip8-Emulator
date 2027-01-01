//! Part D: random numbers, keys, timers and memory opcodes.
mod common;
use chip8_core::*;
use common::*;
use std::collections::HashSet;

// ---------- Task 11: Cxkk, Ex9E, ExA1 ----------

#[test]
fn d01_cxkk_zero_mask_always_gives_zero() {
    let mut c = machine(&[0xC5, 0x00]);
    for _ in 0..50 {
        c.pc = 0x200;
        c.v[5] = 0xFF;
        c.step().unwrap();
        assert_eq!(c.v[5], 0);
    }
}

#[test]
fn d02_cxkk_respects_the_mask_and_actually_varies() {
    let mut c = machine(&[0xC0, 0x0F]);
    let mut seen = HashSet::new();
    for _ in 0..300 {
        c.pc = 0x200;
        c.step().unwrap();
        assert!(c.v[0] <= 0x0F, "got {:#X}, which has bits outside the mask", c.v[0]);
        seen.insert(c.v[0]);
    }
    assert!(seen.len() >= 8, "only {} distinct values in 300 draws", seen.len());
}

#[test]
fn d03_ex9e_skips_when_the_key_is_down() {
    let down = exec_op(0xE09E, |c| {
        c.v[0] = 0xA;
        c.keys[0xA] = true;
    });
    assert_eq!(down.pc, 0x204);
    let up = exec_op(0xE09E, |c| {
        c.v[0] = 0xA;
        c.keys[0xB] = true;
    });
    assert_eq!(up.pc, 0x202);
}

#[test]
fn d04_exa1_skips_when_the_key_is_up() {
    let down = exec_op(0xE0A1, |c| {
        c.v[0] = 0xA;
        c.keys[0xA] = true;
    });
    assert_eq!(down.pc, 0x202);
    let up = exec_op(0xE0A1, |c| c.v[0] = 0xA);
    assert_eq!(up.pc, 0x204);
}

#[test]
fn d05_only_the_low_nibble_of_vx_picks_the_key() {
    // 0x1F must not index out of bounds: it means key 0xF.
    let c = exec_op(0xE09E, |c| {
        c.v[0] = 0x1F;
        c.keys[0xF] = true;
    });
    assert_eq!(c.pc, 0x204);
}

// ---------- Task 12: timers and Fx1E ----------

#[test]
fn d06_fx07_reads_the_delay_timer() {
    let c = exec_op(0xF307, |c| c.delay_timer = 42);
    assert_eq!(c.v[3], 42);
}

#[test]
fn d07_fx15_and_fx18_set_the_timers() {
    let c = exec_op(0xF415, |c| c.v[4] = 60);
    assert_eq!(c.delay_timer, 60);
    assert_eq!(c.sound_timer, 0);
    let c = exec_op(0xF418, |c| c.v[4] = 30);
    assert_eq!(c.sound_timer, 30);
    assert_eq!(c.delay_timer, 0);
    assert!(c.is_beeping());
}

#[test]
fn d08_tick_timers_counts_down_and_stops_at_zero() {
    let mut c = Chip8::new();
    c.delay_timer = 2;
    c.sound_timer = 1;
    c.tick_timers();
    assert_eq!((c.delay_timer, c.sound_timer), (1, 0));
    c.tick_timers();
    assert_eq!((c.delay_timer, c.sound_timer), (0, 0));
    c.tick_timers();
    assert_eq!((c.delay_timer, c.sound_timer), (0, 0));
    assert!(!c.is_beeping());
}

#[test]
fn d09_fx1e_adds_to_i_without_masking_or_flags() {
    let c = exec_op(0xF01E, |c| {
        c.i = 0x300;
        c.v[0] = 0x20;
        c.v[0xF] = 9;
    });
    assert_eq!(c.i, 0x320);
    assert_eq!(c.v[0xF], 9, "Fx1E must not touch VF");
    let c = exec_op(0xF01E, |c| {
        c.i = 0xFFF;
        c.v[0] = 1;
        c.v[0xF] = 9;
    });
    assert_eq!(c.i, 0x1000, "I is not wrapped back into memory");
    assert_eq!(c.v[0xF], 9, "not even when I passes 0xFFF");
}

// ---------- Task 13: Fx0A and Fx29 ----------

#[test]
fn d10_fx0a_waits_by_not_advancing() {
    let mut c = machine(&[0xF0, 0x0A]);
    c.v[0] = 0xEE;
    c.step().unwrap();
    assert_eq!(c.pc, 0x200, "no key is down, so the same instruction must run again");
    assert_eq!(c.v[0], 0xEE);
    c.step().unwrap();
    assert_eq!(c.pc, 0x200);
}

#[test]
fn d11_fx0a_stores_the_lowest_pressed_key() {
    let mut c = machine(&[0xF0, 0x0A]);
    c.step().unwrap();
    c.keys[9] = true;
    c.keys[7] = true;
    c.step().unwrap();
    assert_eq!(c.v[0], 7);
    assert_eq!(c.pc, 0x202);
}

#[test]
fn d12_fx29_points_i_at_the_font_digit() {
    for digit in 0..16u8 {
        let c = exec_op(0xF029, |c| c.v[0] = digit);
        assert_eq!(c.i as usize, FONT_START + digit as usize * 5, "digit {:X}", digit);
    }
    let c = exec_op(0xF029, |c| c.v[0] = 0x1A);
    assert_eq!(c.i as usize, FONT_START + 0xA * 5, "only the low nibble counts");
}

// ---------- Task 14: Fx33, Fx55, Fx65 ----------

#[test]
fn d13_fx33_stores_decimal_digits() {
    for (n, digits) in [(254u8, [2u8, 5, 4]), (7, [0, 0, 7]), (0, [0, 0, 0]), (100, [1, 0, 0])] {
        let c = exec_op(0xF033, |c| {
            c.v[0] = n;
            c.i = 0x300;
        });
        assert_eq!(&c.memory[0x300..0x303], &digits, "BCD of {n}");
        assert_eq!(c.i, 0x300, "Fx33 must not change I");
    }
}

#[test]
fn d14_fx33_must_fit_in_memory() {
    let mut c = machine(&[0xF0, 0x33]);
    c.i = 4093;
    c.step().unwrap();
    let mut c = machine(&[0xF0, 0x33]);
    c.i = 4094;
    assert_eq!(c.step(), Err(Chip8Error::MemoryOutOfBounds(4096)));
    let mut c = machine(&[0xF0, 0x33]);
    c.i = 0x1063; // I can be pushed past memory with Fx1E
    assert_eq!(c.step(), Err(Chip8Error::MemoryOutOfBounds(0x1063)));
}

#[test]
fn d15_fx55_stores_v0_through_vx() {
    let c = exec_op(0xF355, |c| {
        c.i = 0x300;
        c.v[..5].copy_from_slice(&[1, 2, 3, 4, 5]);
    });
    assert_eq!(&c.memory[0x300..0x305], &[1, 2, 3, 4, 0], "V0..=V3 are stored, V4 is not");
    assert_eq!(c.i, 0x300, "I is left unchanged");
    let c = exec_op(0xF055, |c| {
        c.i = 0x300;
        c.v[0] = 9;
        c.v[1] = 9;
    });
    assert_eq!(&c.memory[0x300..0x302], &[9, 0], "F055 stores exactly one register");
}

#[test]
fn d16_fx65_loads_v0_through_vx() {
    let c = exec_op(0xF365, |c| {
        c.i = 0x300;
        c.memory[0x300..0x305].copy_from_slice(&[10, 20, 30, 40, 50]);
        c.v[4] = 0xEE;
    });
    assert_eq!(&c.v[..5], &[10, 20, 30, 40, 0xEE], "V4 is not loaded");
    assert_eq!(c.i, 0x300, "I is left unchanged");
}

#[test]
fn d17_fx55_and_fx65_must_fit_in_memory() {
    for op in [0xF755u16, 0xF765] {
        let mut ok = machine(&op.to_be_bytes());
        ok.i = 4088; // 8 bytes: 4088..=4095
        assert_eq!(ok.step(), Ok(()), "opcode {:04X} fits exactly", op);
        let mut bad = machine(&op.to_be_bytes());
        bad.i = 4089; // 8 bytes: 4089..=4096
        assert_eq!(bad.step(), Err(Chip8Error::MemoryOutOfBounds(4096)), "opcode {:04X}", op);
    }
}

#[test]
fn d18_a_program_that_stores_and_reloads_registers() {
    let rom = [
        0x60, 0x11, // V0 = 0x11
        0x61, 0x22, // V1 = 0x22
        0x62, 0x33, // V2 = 0x33
        0xA3, 0x00, // I = 0x300
        0xF2, 0x55, // store V0..V2
        0x60, 0x00, // V0 = 0
        0x61, 0x00, // V1 = 0
        0x62, 0x00, // V2 = 0
        0xF2, 0x65, // load V0..V2
    ];
    let mut c = machine(&rom);
    run_steps(&mut c, 9);
    assert_eq!(&c.v[..3], &[0x11, 0x22, 0x33]);
}

// ---------- unknown E and F opcodes ----------

#[test]
fn d19_unused_e_and_f_opcodes_are_errors() {
    for op in [0xE000u16, 0xE0A0, 0xE09F, 0xF000, 0xF0FF, 0xF001, 0xF002, 0xF0AA] {
        let mut c = machine(&op.to_be_bytes());
        assert_eq!(c.step(), Err(Chip8Error::UnknownOpcode(op)), "opcode {:04X}", op);
    }
}
