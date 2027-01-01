//! Part A: the machine, fetching, and the display opcodes.
mod common;
use chip8_core::*;
use common::*;

// ---------- Task 1: new + load_rom ----------

#[test]
fn a01_new_starts_clean() {
    let c = Chip8::new();
    assert_eq!(c.pc, 0x200);
    assert_eq!(c.i, 0);
    assert_eq!(c.v, [0u8; 16]);
    assert!(c.stack.is_empty());
    assert_eq!((c.delay_timer, c.sound_timer), (0, 0));
    assert!(c.display.iter().all(|&p| !p));
    assert!(c.keys.iter().all(|&k| !k));
    assert_eq!(c.memory[0x200], 0);
}

#[test]
fn a02_new_stores_font_at_0x50() {
    let c = Chip8::new();
    assert_eq!(FONT.len(), 80);
    assert_eq!(&c.memory[FONT_START..FONT_START + 80], &FONT[..]);
    assert_eq!(&c.memory[0x50..0x55], &[0xF0, 0x90, 0x90, 0x90, 0xF0]);
    assert_eq!(c.memory[0x4F], 0, "nothing belongs just below the font");
    assert_eq!(c.memory[0xA0], 0, "nothing belongs just above the font");
}

#[test]
fn a03_load_rom_copies_to_0x200() {
    let mut c = Chip8::new();
    c.load_rom(&[0xDE, 0xAD, 0xBE]).unwrap();
    assert_eq!(&c.memory[0x200..0x203], &[0xDE, 0xAD, 0xBE]);
    assert_eq!(c.memory[0x203], 0);
    assert_eq!(c.memory[0x1FF], 0);
    assert_eq!(c.pc, 0x200, "loading must not move the pc");
}

#[test]
fn a04_load_rom_size_limit() {
    let mut c = Chip8::new();
    assert_eq!(c.load_rom(&vec![0xAB; 3584]), Ok(()));
    assert_eq!(c.memory[4095], 0xAB, "a 3584-byte rom fills memory exactly");
    let mut c = Chip8::new();
    assert_eq!(c.load_rom(&vec![0xAB; 3585]), Err(Chip8Error::RomTooLarge(3585)));
}

// ---------- Task 2: fetch + step skeleton ----------

#[test]
fn a05_fetch_is_big_endian_and_advances_pc() {
    let mut c = machine(&[0x12, 0x34, 0xAB, 0xCD]);
    assert_eq!(c.fetch(), Ok(0x1234));
    assert_eq!(c.pc, 0x202);
    assert_eq!(c.fetch(), Ok(0xABCD));
    assert_eq!(c.pc, 0x204);
}

#[test]
fn a06_fetch_at_the_end_of_memory() {
    let mut c = Chip8::new();
    c.pc = 4094;
    assert_eq!(c.fetch(), Ok(0), "bytes 4094 and 4095 both exist");
    assert_eq!(c.pc, 4096);
    c.pc = 4095;
    assert_eq!(c.fetch(), Err(Chip8Error::PcOutOfBounds(4095)));
    c.pc = 4096;
    assert_eq!(c.fetch(), Err(Chip8Error::PcOutOfBounds(4096)));
}

#[test]
fn a07_unknown_opcodes_report_the_whole_opcode() {
    let mut c = machine(&[0x01, 0x23]);
    assert_eq!(c.step(), Err(Chip8Error::UnknownOpcode(0x0123)));
    let mut empty = Chip8::new();
    assert_eq!(empty.step(), Err(Chip8Error::UnknownOpcode(0x0000)));
}

// ---------- Task 3: simple opcodes ----------

#[test]
fn a08_00e0_clears_the_screen() {
    let mut c = machine(&[0x00, 0xE0]);
    for p in c.display.iter_mut() {
        *p = true;
    }
    c.step().unwrap();
    assert!(c.display.iter().all(|&p| !p));
    assert_eq!(c.pc, 0x202);
}

#[test]
fn a09_1nnn_jumps() {
    let c = exec_op(0x1ABC, |_| {});
    assert_eq!(c.pc, 0xABC);
    let c = exec_op(0x1200, |_| {});
    assert_eq!(c.pc, 0x200);
}

#[test]
fn a10_6xkk_sets_every_register() {
    for x in 0..16u8 {
        let c = exec_op(0x6000 | ((x as u16) << 8) | (0xA0 + x as u16), |_| {});
        assert_eq!(c.v[x as usize], 0xA0 + x, "register V{:X}", x);
        assert_eq!(c.pc, 0x202);
    }
}

#[test]
fn a11_7xkk_adds_with_wrapping_and_never_touches_vf() {
    let c = exec_op(0x7305, |c| c.v[3] = 250);
    assert_eq!(c.v[3], 255);
    let c = exec_op(0x730A, |c| {
        c.v[3] = 250;
        c.v[0xF] = 9;
    });
    assert_eq!(c.v[3], 4, "250 + 10 wraps to 4");
    assert_eq!(c.v[0xF], 9, "7xkk must not touch VF");
    let c = exec_op(0x7F01, |c| c.v[0xF] = 0xFF);
    assert_eq!(c.v[0xF], 0, "VF used as an ordinary operand wraps too");
}

#[test]
fn a12_annn_sets_i() {
    let c = exec_op(0xAFED, |_| {});
    assert_eq!(c.i, 0xFED);
    assert_eq!(c.pc, 0x202);
}

// ---------- Task 4: Dxyn ----------

#[test]
fn a13_draws_the_font_zero() {
    let mut c = machine(&[0xA0, 0x50, 0xD0, 0x15]);
    run_steps(&mut c, 2);
    assert_eq!(lit(&c), art(&["####", "#..#", "#..#", "#..#", "####"], 0, 0));
    assert_eq!(c.v[0xF], 0);
    assert_eq!(c.i, 0x50, "Dxyn must not change I");
}

#[test]
fn a14_drawing_twice_erases_and_sets_vf() {
    let mut c = machine(&[0xA0, 0x50, 0xD0, 0x15, 0xD0, 0x15]);
    c.v[0xF] = 1; // a first draw with no collision must reset this to 0
    run_steps(&mut c, 2);
    assert_eq!(c.v[0xF], 0);
    assert!(!lit(&c).is_empty());
    run_steps(&mut c, 1);
    assert!(lit(&c).is_empty(), "XOR-ing the same sprite twice erases it");
    assert_eq!(c.v[0xF], 1);
}

#[test]
fn a15_vf_only_reports_pixels_turned_off() {
    // Three draws of one row at (0,0): 1111_0000, then 0000_1111, then 0001_1000.
    let mut c = machine(&[0xA3, 0x00, 0xD0, 0x11, 0xA3, 0x01, 0xD0, 0x11, 0xA3, 0x02, 0xD0, 0x11]);
    c.memory[0x300] = 0xF0;
    c.memory[0x301] = 0x0F;
    c.memory[0x302] = 0x18;
    run_steps(&mut c, 2);
    assert_eq!(c.v[0xF], 0);
    run_steps(&mut c, 2);
    assert_eq!(c.v[0xF], 0, "no overlap, so no collision");
    assert_eq!(lit(&c), art(&["########"], 0, 0));
    run_steps(&mut c, 2);
    assert_eq!(c.v[0xF], 1, "pixels 3 and 4 were lit and got turned off");
    assert_eq!(lit(&c), art(&["###..###"], 0, 0));
}

#[test]
fn a16_start_coordinates_wrap_around() {
    let mut c = machine(&[0xA3, 0x00, 0xD0, 0x11]);
    c.memory[0x300] = 0x80;
    c.v[0] = 70; // 70 mod 64 = 6
    c.v[1] = 33; // 33 mod 32 = 1
    run_steps(&mut c, 2);
    assert_eq!(lit(&c), vec![(6, 1)]);
}

#[test]
fn a17_sprites_clip_at_the_right_edge() {
    let mut c = machine(&[0xA3, 0x00, 0xD0, 0x11]);
    c.memory[0x300] = 0xFF;
    c.v[0] = 60;
    run_steps(&mut c, 2);
    assert_eq!(lit(&c), art(&["####"], 60, 0), "only columns 60..63 exist; nothing wraps to column 0");
}

#[test]
fn a18_sprites_clip_at_the_bottom_edge() {
    let mut c = machine(&[0xA3, 0x00, 0xD0, 0x12]);
    c.memory[0x300] = 0xFF;
    c.memory[0x301] = 0xFF;
    c.v[1] = 31;
    run_steps(&mut c, 2);
    assert_eq!(lit(&c), art(&["########"], 0, 31), "row 32 must not wrap to row 0");
}

#[test]
fn a19_zero_rows_draws_nothing_but_still_clears_vf() {
    let mut c = machine(&[0xA3, 0x00, 0xD0, 0x10]);
    c.memory[0x300] = 0xFF;
    c.v[0xF] = 1;
    run_steps(&mut c, 2);
    assert!(lit(&c).is_empty());
    assert_eq!(c.v[0xF], 0);
}

#[test]
fn a20_vf_can_be_the_x_register() {
    // DF11: x = VF, y = V1. The coordinate is read BEFORE VF is overwritten with the flag.
    let mut c = machine(&[0xA3, 0x00, 0xDF, 0x11]);
    c.memory[0x300] = 0xFF;
    c.v[0xF] = 3;
    c.v[1] = 0;
    run_steps(&mut c, 2);
    assert_eq!(lit(&c), art(&["########"], 3, 0));
    assert_eq!(c.v[0xF], 0, "no collision, so the flag is 0");
}

#[test]
fn a21_sprite_data_must_be_inside_memory() {
    let mut c = machine(&[0xAF, 0xFF, 0xD0, 0x12]);
    c.step().unwrap();
    assert_eq!(c.step(), Err(Chip8Error::MemoryOutOfBounds(4096)));
    assert!(lit(&c).is_empty(), "a failed draw must not draw anything");
}

#[test]
fn a22_a_small_program_draws_0_and_f() {
    let rom = [
        0x00, 0xE0, // 0x200: clear
        0xA0, 0x50, // 0x202: I = 0x050 (font digit 0)
        0x61, 0x02, // 0x204: V1 = 2  (x)
        0x62, 0x01, // 0x206: V2 = 1  (y)
        0xD1, 0x25, // 0x208: draw 5 rows at (V1, V2)
        0xA0, 0x9B, // 0x20A: I = 0x09B (font digit F, which is 0x50 + 15 * 5)
        0x61, 0x08, // 0x20C: V1 = 8
        0xD1, 0x25, // 0x20E: draw
        0x12, 0x10, // 0x210: jump to self
    ];
    let mut c = machine(&rom);
    run_steps(&mut c, 40);
    let mut expected = art(&["####", "#..#", "#..#", "#..#", "####"], 2, 1);
    expected.extend(art(&["####", "#...", "####", "#...", "#..."], 8, 1));
    expected.sort_by_key(|&(x, y)| (y, x));
    assert_eq!(lit(&c), expected, "\n{}", c.display_ascii());
    assert_eq!(c.pc, 0x210, "the program ends in a jump-to-self loop");
}
