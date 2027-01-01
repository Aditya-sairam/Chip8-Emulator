//! Part B: calls, returns, skips and jumps.
mod common;
use chip8_core::*;
use common::*;

// ---------- Task 5: 2nnn / 00EE ----------

#[test]
fn b01_call_and_return_round_trip() {
    let rom = [
        0x22, 0x06, // 0x200: call 0x206
        0x60, 0x01, // 0x202: V0 = 1   (runs after the return)
        0x12, 0x04, // 0x204: jump to self
        0x61, 0x05, // 0x206: V1 = 5
        0x00, 0xEE, // 0x208: return
    ];
    let mut c = machine(&rom);
    run_steps(&mut c, 1);
    assert_eq!(c.pc, 0x206);
    assert_eq!(c.stack, vec![0x202], "the return address is the instruction AFTER the call");
    run_steps(&mut c, 1);
    assert_eq!(c.v[1], 5);
    run_steps(&mut c, 1);
    assert_eq!(c.pc, 0x202);
    assert!(c.stack.is_empty());
    run_steps(&mut c, 1);
    assert_eq!(c.v[0], 1);
    assert_eq!(c.pc, 0x204);
}

#[test]
fn b02_returning_with_an_empty_stack_is_an_error() {
    let mut c = machine(&[0x00, 0xEE]);
    assert_eq!(c.step(), Err(Chip8Error::StackUnderflow));
}

#[test]
fn b03_the_stack_holds_exactly_16_calls() {
    let mut c = machine(&[0x22, 0x00]); // calls itself forever
    run_steps(&mut c, 16);
    assert_eq!(c.stack.len(), 16);
    assert_eq!(c.step(), Err(Chip8Error::StackOverflow));
}

#[test]
fn b04_nested_calls_return_in_order() {
    let rom = [
        0x22, 0x04, // 0x200: call 0x204
        0x12, 0x02, // 0x202: jump to self
        0x22, 0x08, // 0x204: call 0x208
        0x00, 0xEE, // 0x206: return
        0x00, 0xEE, // 0x208: return
    ];
    let mut c = machine(&rom);
    run_steps(&mut c, 2);
    assert_eq!(c.stack, vec![0x202, 0x206]);
    run_steps(&mut c, 1);
    assert_eq!(c.pc, 0x206);
    run_steps(&mut c, 1);
    assert_eq!(c.pc, 0x202);
    assert!(c.stack.is_empty());
}

// ---------- Task 6: skips ----------

/// Run one 2-byte instruction at 0x200 and say whether it skipped the next instruction.
fn skips(op: [u8; 2], setup: impl FnOnce(&mut Chip8)) -> bool {
    let mut c = machine(&op);
    setup(&mut c);
    c.step().unwrap();
    match c.pc {
        0x204 => true,
        0x202 => false,
        other => panic!("pc should be 0x202 or 0x204 after a skip test, got {:#X}", other),
    }
}

#[test]
fn b05_3xkk_skips_if_equal() {
    assert!(skips([0x30, 0x05], |c| c.v[0] = 5));
    assert!(!skips([0x30, 0x05], |c| c.v[0] = 6));
    assert!(skips([0x3F, 0xFF], |c| c.v[0xF] = 0xFF));
}

#[test]
fn b06_4xkk_skips_if_not_equal() {
    assert!(!skips([0x40, 0x05], |c| c.v[0] = 5));
    assert!(skips([0x40, 0x05], |c| c.v[0] = 6));
}

#[test]
fn b07_5xy0_skips_if_registers_equal() {
    assert!(skips([0x51, 0x20], |c| {
        c.v[1] = 9;
        c.v[2] = 9;
    }));
    assert!(!skips([0x51, 0x20], |c| {
        c.v[1] = 9;
        c.v[2] = 8;
    }));
}

#[test]
fn b08_9xy0_skips_if_registers_differ() {
    assert!(!skips([0x91, 0x20], |c| {
        c.v[1] = 9;
        c.v[2] = 9;
    }));
    assert!(skips([0x91, 0x20], |c| {
        c.v[1] = 9;
        c.v[2] = 8;
    }));
}

#[test]
fn b09_5xy_and_9xy_need_a_zero_last_nibble() {
    let mut c = machine(&[0x51, 0x21]);
    assert_eq!(c.step(), Err(Chip8Error::UnknownOpcode(0x5121)));
    let mut c = machine(&[0x91, 0x2F]);
    assert_eq!(c.step(), Err(Chip8Error::UnknownOpcode(0x912F)));
}

#[test]
fn b10_a_skip_jumps_over_a_whole_instruction() {
    let rom = [
        0x60, 0x07, // V0 = 7
        0x30, 0x07, // skip next if V0 == 7
        0x61, 0xFF, // V1 = 0xFF   (must be skipped)
        0x62, 0x01, // V2 = 1
    ];
    let mut c = machine(&rom);
    run_steps(&mut c, 3);
    assert_eq!(c.v[1], 0);
    assert_eq!(c.v[2], 1);
}

// ---------- Task 7: Bnnn ----------

#[test]
fn b11_bnnn_jumps_to_nnn_plus_v0() {
    let c = exec_op(0xB300, |c| c.v[0] = 0x10);
    assert_eq!(c.pc, 0x310);
    let c = exec_op(0xB300, |c| c.v[0] = 0x00);
    assert_eq!(c.pc, 0x300);
}

#[test]
fn b12_bnnn_may_land_outside_memory_and_the_next_fetch_fails() {
    let mut c = machine(&[0xBF, 0xFF]);
    c.v[0] = 0x10;
    c.step().unwrap();
    assert_eq!(c.pc, 0x100F);
    assert_eq!(c.step(), Err(Chip8Error::PcOutOfBounds(0x100F)));
}
