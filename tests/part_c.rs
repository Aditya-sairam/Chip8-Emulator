//! Part C: the 8xy_ arithmetic and logic opcodes.
mod common;
use chip8_core::*;
use common::*;

// ---------- Task 8: copy and logic ----------

#[test]
fn c01_8xy0_copies_vy_into_vx() {
    let c = exec_op(0x8120, |c| c.v[2] = 0x5A);
    assert_eq!(c.v[1], 0x5A);
    assert_eq!(c.v[2], 0x5A);
}

#[test]
fn c02_or_and_xor() {
    let c = exec_op(0x8121, |c| {
        c.v[1] = 0b1100;
        c.v[2] = 0b1010;
    });
    assert_eq!(c.v[1], 0b1110);
    let c = exec_op(0x8122, |c| {
        c.v[1] = 0b1100;
        c.v[2] = 0b1010;
    });
    assert_eq!(c.v[1], 0b1000);
    let c = exec_op(0x8123, |c| {
        c.v[1] = 0b1100;
        c.v[2] = 0b1010;
    });
    assert_eq!(c.v[1], 0b0110);
    assert_eq!(c.v[2], 0b1010, "Vy is never modified");
}

#[test]
fn c03_logic_ops_leave_vf_alone() {
    for op in [0x8121u16, 0x8122, 0x8123] {
        let c = exec_op(op, |c| c.v[0xF] = 7);
        assert_eq!(c.v[0xF], 7, "opcode {:04X} must not touch VF", op);
    }
}

// ---------- Task 9: add and subtract ----------

#[test]
fn c04_8xy4_add_with_carry_exhaustive() {
    let mut c = machine(&[0x80, 0x14]);
    for a in 0..=255u8 {
        for b in 0..=255u8 {
            c.pc = 0x200;
            c.v[0] = a;
            c.v[1] = b;
            c.v[0xF] = 0xAA;
            c.step().unwrap();
            let (sum, carry) = a.overflowing_add(b);
            assert_eq!((c.v[0], c.v[0xF]), (sum, carry as u8), "8014 with a={a} b={b}");
        }
    }
}

#[test]
fn c05_8xy5_subtract_exhaustive() {
    let mut c = machine(&[0x80, 0x15]);
    for a in 0..=255u8 {
        for b in 0..=255u8 {
            c.pc = 0x200;
            c.v[0] = a;
            c.v[1] = b;
            c.v[0xF] = 0xAA;
            c.step().unwrap();
            assert_eq!(
                (c.v[0], c.v[0xF]),
                (a.wrapping_sub(b), (a >= b) as u8),
                "8015 with a={a} b={b}"
            );
        }
    }
}

#[test]
fn c06_8xy7_reverse_subtract_exhaustive() {
    let mut c = machine(&[0x80, 0x17]);
    for a in 0..=255u8 {
        for b in 0..=255u8 {
            c.pc = 0x200;
            c.v[0] = a;
            c.v[1] = b;
            c.v[0xF] = 0xAA;
            c.step().unwrap();
            assert_eq!(
                (c.v[0], c.v[0xF]),
                (b.wrapping_sub(a), (b >= a) as u8),
                "8017 with a={a} b={b}"
            );
        }
    }
}

#[test]
fn c07_the_flag_is_written_after_the_result_when_vf_is_the_destination() {
    // 8F04 means VF = VF + V0. The carry flag is stored last, so it wins.
    let c = exec_op(0x8F04, |c| {
        c.v[0xF] = 200;
        c.v[0] = 100;
    });
    assert_eq!(c.v[0xF], 1);
    let c = exec_op(0x8F05, |c| {
        c.v[0xF] = 10;
        c.v[0] = 3;
    });
    assert_eq!(c.v[0xF], 1, "10 - 3 does not borrow");
    let c = exec_op(0x8F07, |c| {
        c.v[0xF] = 10;
        c.v[0] = 3;
    });
    assert_eq!(c.v[0xF], 0, "V0 - VF = 3 - 10 borrows");
    let c = exec_op(0x8FF4, |c| c.v[0xF] = 200);
    assert_eq!(c.v[0xF], 1);
}

#[test]
fn c08_vf_as_a_source_is_read_before_it_changes() {
    let c = exec_op(0x80F4, |c| {
        c.v[0] = 200;
        c.v[0xF] = 100;
    });
    assert_eq!(c.v[0], 44);
    assert_eq!(c.v[0xF], 1);
    let c = exec_op(0x80F5, |c| {
        c.v[0] = 100;
        c.v[0xF] = 200;
    });
    assert_eq!(c.v[0], 156);
    assert_eq!(c.v[0xF], 0);
}

// ---------- Task 10: shifts ----------

#[test]
fn c09_8xy6_shifts_vx_right_and_ignores_vy() {
    let c = exec_op(0x8016, |c| {
        c.v[0] = 0b0000_0101;
        c.v[1] = 0xFF;
    });
    assert_eq!(c.v[0], 0b0000_0010);
    assert_eq!(c.v[0xF], 1);
    assert_eq!(c.v[1], 0xFF, "Vy is neither read nor written");
}

#[test]
fn c10_8xye_shifts_vx_left_and_ignores_vy() {
    let c = exec_op(0x801E, |c| {
        c.v[0] = 0b1000_0001;
        c.v[1] = 0x55;
    });
    assert_eq!(c.v[0], 0b0000_0010);
    assert_eq!(c.v[0xF], 1);
    assert_eq!(c.v[1], 0x55);
}

#[test]
fn c11_shifts_exhaustive() {
    let mut r = machine(&[0x80, 0x16]);
    let mut l = machine(&[0x80, 0x1E]);
    for v in 0..=255u8 {
        r.pc = 0x200;
        r.v[0] = v;
        r.v[0xF] = 0xAA;
        r.step().unwrap();
        assert_eq!((r.v[0], r.v[0xF]), (v >> 1, v & 1), "8016 with v={v}");
        l.pc = 0x200;
        l.v[0] = v;
        l.v[0xF] = 0xAA;
        l.step().unwrap();
        assert_eq!((l.v[0], l.v[0xF]), (v << 1, v >> 7), "801E with v={v}");
    }
}

#[test]
fn c12_shift_with_vf_as_x_leaves_the_flag() {
    // VF = 0b110: the shifted-out bit is 0, and it is written last.
    let c = exec_op(0x8F06, |c| c.v[0xF] = 0b110);
    assert_eq!(c.v[0xF], 0);
    let c = exec_op(0x8F0E, |c| c.v[0xF] = 0b1000_0000);
    assert_eq!(c.v[0xF], 1);
}

#[test]
fn c13_unused_8xy_codes_are_errors() {
    for n in [0x8u16, 0x9, 0xA, 0xB, 0xC, 0xD, 0xF] {
        let op = 0x8010 | n;
        let mut c = machine(&op.to_be_bytes());
        assert_eq!(c.step(), Err(Chip8Error::UnknownOpcode(op)), "opcode {:04X}", op);
    }
}
