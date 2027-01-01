//! CHIP-8 core: no window, no keyboard, no clock. Just the machine.
//!
//! Read the assignment for the exact behavior of every opcode.
//! Do NOT change any signature or any public field name below, and do NOT edit
//! anything in the `tests/` folder.

#![allow(unused_variables)] // TODO: delete this line once every function body is written.

use std::cmp::max;

use crate::Chip8Error::{MemoryOutOfBounds, PcOutOfBounds, RomTooLarge};

pub const MEMORY_SIZE: usize = 4096;
pub const PROGRAM_START: usize = 0x200;
pub const FONT_START: usize = 0x050;
pub const WIDTH: usize = 64;
pub const HEIGHT: usize = 32;
pub const STACK_SIZE: usize = 16;

/// The built-in font: 16 digits (0-F), 5 bytes each.
pub const FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

/// Everything that can go wrong while running a program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chip8Error {
    /// The opcode is not one this machine supports. Carries the full opcode.
    UnknownOpcode(u16),
    /// A call (2nnn) was made with 16 return addresses already on the stack.
    StackOverflow,
    /// A return (00EE) was made with nothing on the stack.
    StackUnderflow,
    /// An instruction fetch would read outside memory. Carries the pc.
    PcOutOfBounds(u16),
    /// A memory access would leave memory. Carries the LOWEST address of the
    /// accessed range that does not exist.
    MemoryOutOfBounds(usize),
    /// The ROM does not fit between 0x200 and the end of memory. Carries its length.
    RomTooLarge(usize),
}

fn helper_bit_spliter(res:&mut u16) -> Vec<u32>{
    let mut res_vec:Vec<u32> = vec![];
    while *res > 0 {
        let  mut temp = 1_u16;
        while temp*2 <= *res {
            temp *= 2;
        }
    
        *res -= temp;
        res_vec.push(temp.ilog2());
    }
    res_vec
}
// 

fn get_bit(byte: u8, index: u8) -> bool {
    // let mut res_vec = vec![];
    let mut res = byte as u16;
    let res_vec = helper_bit_spliter(&mut res);
    for ele in res_vec.iter(){
        let temp = 7-ele;
        if temp as u8 == index{
           return true; 
        }
    }
    false
    
}

pub struct Chip8 {
    pub memory: [u8; MEMORY_SIZE],
    /// Registers V0..VF. VF doubles as the flag register.
    pub v: [u8; 16],
    /// The index register.
    pub i: u16,
    pub pc: u16,
    /// Return addresses. At most STACK_SIZE entries.
    pub stack: Vec<u16>,
    pub delay_timer: u8,
    pub sound_timer: u8,
    /// Row-major: the pixel at column x, row y is display[y * WIDTH + x].
    pub display: [bool; WIDTH * HEIGHT],
    /// keys[k] is true while key k (0x0..=0xF) is held down.
    pub keys: [bool; 16],
    rng_state: u32,
}

impl Default for Chip8 {
    fn default() -> Self {
        Self::new()
    }
}


fn big_indian_converter(hn: u8, ln: u8) -> u16 {
    // let hi = high_nibble(hn) as u16;
    // let low = low_nibble(ln);
    let mut hi = hn as u16;
    hi = hi << 8; 
    
    hi  | ln as u16
}

fn split_nibbles(op: u16) -> (u8, u8, u8, u8) {
    let first_nibble = (op >> 12) as u8;
   
    let second_nibble = ((op & 0b0000_1111_0000_0000) >> 8) as u8;
    let third_nibble = ((op & 0b0000_0000_1111_0000) >> 4) as u8;
    let fourth_nibble = (op & 0b0000_0000_0000_1111) as u8;
    (first_nibble,second_nibble,third_nibble,fourth_nibble)
}

fn implement_nnn(op: u16) -> u16 {
    (op << 4) >> 4
}
fn implement_kk(op: u16) -> u8 {
    ((op << 8) >> 8) as u8
}

impl Chip8 {
    /// A fresh machine: everything zeroed except the font (stored at FONT_START),
    /// pc = PROGRAM_START, and the rng seeded.
    pub fn new() -> Chip8 {
        let mut chip8 = Chip8{
            memory: [0;MEMORY_SIZE],
            v: [0;16],
            i: 0,
            pc: PROGRAM_START as u16,
            stack: Vec::new(),
            delay_timer: 0,
            sound_timer: 0, 
            display: [false; WIDTH*HEIGHT],
            keys: [false;16],
            rng_state: 6,
        };
        let mut iterator = FONT_START;
        for val in FONT.iter(){
            chip8.memory[iterator] = *val;
            iterator += 1;
        }
        chip8

    }

    fn implement_clear_screen(&mut self) {
        for pixel in self.display.iter_mut(){
            *pixel = *pixel ^ *pixel;
        }
    }

    /// Copy `rom` into memory starting at PROGRAM_START.
    /// Errors: Chip8Error::RomTooLarge(rom.len()) if it does not fit.
    pub fn load_rom(&mut self, rom: &[u8]) -> Result<(), Chip8Error> {
        if rom.len() > 3584 {
            return Err(Chip8Error::RomTooLarge((rom.len())));
        } 
        let mut mem_ind = PROGRAM_START;
        for i in 0..rom.len(){
           

            self.memory[mem_ind] = rom[i];
            mem_ind += 1;
        }
       
       Ok(())
    }
    fn store(&mut self , index:usize, val :u8) -> Result<(), Chip8Error> {
        if(index >= 4096){
            return Err(Chip8Error::MemoryOutOfBounds(index));
        } 
        self.memory[index] = val;
        Ok(())
    }

    /// Read the 2-byte opcode at pc (big-endian), then advance pc by 2.
    /// Errors: Chip8Error::PcOutOfBounds(pc) if both bytes are not inside memory.
    pub fn fetch(&mut self) -> Result<u16, Chip8Error> {
        if self.pc +2 > MEMORY_SIZE as u16 {
            return Err(PcOutOfBounds((self.pc)));
        }
       
        let high_nibble = self.memory[self.pc as usize];
        let low_nibble = self.memory[(self.pc+1) as usize];
        let res = big_indian_converter(high_nibble,low_nibble);
        self.pc += 2;
       
        Ok(res)
        
    }

    fn implement_call(&mut self) -> Result<(),Chip8Error> {
        match self.stack.pop() {
            Some(val) => {
                self.pc = val;
                Ok(())
            },
            None => {
                Err(Chip8Error::StackUnderflow)
            }
        }
    }

    /// Run exactly one instruction: fetch, decode, execute.
    pub fn step(&mut self) -> Result<(), Chip8Error> {

        
        // let op_code =  match self.fetch()?;
        let op_code = match self.fetch() {
            Ok(val) => val,
            Err(e) => return Err(e),
        };

        let op_codes = split_nibbles(op_code);
        match op_codes  {
            (0,0,14,0) =>{
                self.implement_clear_screen();
                Ok(())
            },
            (0,0,14,14) => {
                self.implement_call()
            },
            (1,_,_,_) =>{
                self.pc = implement_nnn(op_code);
                Ok(())
            },
            (2,_,_,_) =>{
                if(self.stack.len() >= STACK_SIZE) {
                    return Err(Chip8Error::StackOverflow);
                }
                self.stack.push(self.pc);
                self.pc = implement_nnn(op_code);
                Ok(())
            },
            (3,x,_,_) => {
                if(self.v[x as  usize] == implement_kk(op_code)){
                    self.pc += 2;
                }
                Ok(())
            },
            (4,x,_,_) => {
                if(self.v[x as  usize] != implement_kk(op_code)){
                    self.pc += 2;
                }
                Ok(())
            },
            (5,x,y,0) => {
                if(self.v[x as  usize] == self.v[y as usize]){
                    self.pc += 2;
                }
                Ok(())
            },
            (6,x,_,_) =>{
                self.v[x as usize] = implement_kk(op_code);
                Ok(())
            },
            (7,x,_,_) =>{
                self.v[x as usize] = self.v[x as usize].wrapping_add(implement_kk(op_code));
                Ok(())
            },
            (8,x,y,0) =>{
                self.v[x as usize] = self.v[y as usize];
                Ok(())
            },
            (8,x,y,1) =>{
                self.v[x as usize] = self.v[x as usize] | self.v[y as usize];
                Ok(())
            },
             (8,x,y,2) =>{
                self.v[x as usize] = self.v[x as usize] & self.v[y as usize];
                Ok(())
            },
            (8,x,y,3) =>{
                self.v[x as usize] = self.v[x as usize] ^ self.v[y as usize];
                Ok(())
            },
            (8,x,y,4) =>{
                let (res,flag) = self.v[x as usize].overflowing_add(self.v[y as usize]);
                self.v[x as usize] = res;
                if(flag){
                    self.v[0xF] = 1;
                } else{
                    self.v[0xF] = 0;
                }
                Ok(())
            },
            (8,x,y,5) =>{
                let flag = if(self.v[x as usize] >= self.v[y as usize]) {1} else {0};
                self.v[x as usize] = self.v[x as usize].wrapping_sub(self.v[y as usize]);
                self.v[0xF] = flag;
                Ok(())
            },
            (8,x,_,6) => {
                let shifted_out_bit = get_bit(self.v[x as usize], 7);
                self.v[x as usize] = self.v[x as usize] >> 1;
                self.v[0xF] = shifted_out_bit as u8;
                Ok(())
            },
            (8,x,y,7) => {
                let flag =  if(self.v[y as usize] >= self.v[x as usize]) {1} else {0};
                self.v[x as usize] = self.v[y as usize].wrapping_sub(self.v[x as usize]);
                self.v[0xF] = flag; 
                Ok(())
            },
            (8,x,_,14) =>{
                let shifted_out_bit = get_bit(self.v[x as usize], 0);
                self.v[x as usize] = self.v[x as usize] << 1;
                self.v[0xF] = shifted_out_bit as u8;
                Ok(())
            },
            (9,x,y,0) => {
                if(self.v[x as  usize] != self.v[y as usize]){
                    self.pc += 2;
                }
                Ok(())
            },
            (10,_,_,_)=>{
                self.i = implement_nnn(op_code);
                Ok(())
            },
            (11,_,_,_) => {
                self.pc = implement_nnn(op_code) + self.v[0] as u16;
                Ok(())
            },
            (12,x,_,_) => {
                self.v[x as usize] =  implement_kk(op_code) & self.random_byte();
                Ok(())
            },
            (13,x,y,n) => {
                let bounds_checker = self.i+n as u16;
                if self.i > MEMORY_SIZE as u16{
                    return Err(Chip8Error::MemoryOutOfBounds((self.i as usize)));
                }
                if bounds_checker > MEMORY_SIZE as u16 {
                     return Err(Chip8Error::MemoryOutOfBounds((MEMORY_SIZE)));
                }

                let start_col = self.v[x as usize]% (WIDTH as u8);
                let start_row = self.v[y as usize]% (HEIGHT as u8);
                let mut index_lookup = vec![];
                
                let end_col = if start_col+8 < 64 {start_col+8} else {64};
                let end_row = if start_row+n < 32 {start_row+n} else {32};
                for c in start_row..end_row{
                    for r in start_col..end_col{
                        index_lookup.push((r,c));
                    }
                }
                let mut sprit_vec = vec![];
                for iter in 0..n {
                    let val = self.memory[(self.i + iter as u16) as usize];
                    for sprit_index in 0..8{
                        let val = self.memory[(self.i + iter as u16) as usize];
                        let bit = get_bit(self.memory[(self.i + iter as u16) as usize], sprit_index);
                        sprit_vec.push(bit);
                        
                    }
                }
                let mut sprit_index = 0;
                self.v[0xF] = 0;
                for (row, col) in index_lookup.into_iter(){
                    let product = (col as usize).saturating_mul(WIDTH as usize); 
                    let ind = (product + row as usize) as usize;
                    let pixel_val =  self.display[ind] ^ sprit_vec[sprit_index];
                    if (!pixel_val) && (self.display[ind]) {
                        self.v[0xF] = 1;
                    } 
                    self.display[ind] = pixel_val;
                    sprit_index += 1; 
                }
                
                Ok(())
            },
            (14,x,9,14) => {
                let ind = self.v[x as usize] as usize;
                if self.keys[(ind & 0xF) as usize] {
                    self.pc += 2;
                }
                Ok(())
            },
            (14,x,10,1) => {
                let ind = self.v[x as usize] as usize;
                if !(self.keys[(ind & 0xF)]) {
                    self.pc += 2;
                }
                Ok(())
            },
            (15,x,0,7) => {
                self.v[x as usize] = self.delay_timer;
                Ok(())
            },
            (15,x,0,10) => {
                let mut flaggy = false;
                for (index, key) in self.keys.iter().enumerate(){
                    if *key{
                        self.v[x as usize] = index as u8;
                        flaggy = true;
                        break;
                    }
                }
                if !flaggy{
                    self.pc -= 2;
                }
                Ok(())
            },
            (15,x,1,5) => {
                self.delay_timer = self.v[x as usize];
                Ok(())
            },
            (15,x,1,8) => {
                self.sound_timer = self.v[x as usize];
                Ok(())
            },
            (15,x,1,14) => {
                self.i = self.i.wrapping_add(self.v[x as usize] as u16);
                Ok(())
            },
            (15,x,2,9) => {
                let val = (self.v[(x) as usize] & 0xF) as u16 * 5;
                self.i = ((FONT_START as u16) + (val));
                Ok(())
            },
            (15,x,3,3) => {
                let ones = self.v[x as usize] / 100;
                let remainder = self.v[x as usize] % 100;
                let tens = remainder / 10;
                let hundreds = remainder % 10;
                let index = self.i as usize;
                self.store(index,ones)?;
                self.store(index+1,tens)?;
                self.store(index+2,hundreds)?;
                Ok(())
            },
            (15,x,5,5) => {
                if self.i > MEMORY_SIZE as u16{
                    return Err(Chip8Error::MemoryOutOfBounds((self.i as usize)));
                }
                let mut index = self.i as usize;
                
                let mut registers_copy = Vec::new();
                registers_copy.extend_from_slice(&self.v[..(x+1) as usize]);
                
                for register in registers_copy.iter(){
                    if index >= 4096{
                        println!("It does come here because the index is {}",index);
                        return Err(Chip8Error::MemoryOutOfBounds((4096)));
                    } 
                    self.memory[index as usize] = *register;
                    index += 1;
                    
                }
                Ok(())
            },
            (15,x,6,5) => {
                let mut index = self.i as usize;

                for i in 0..x+1{
                    if(index >= 4096){
                        return Err(Chip8Error::MemoryOutOfBounds((4096)));
                    }
                    self.v[i as usize] = self.memory[index];
                    index += 1;
                }
                Ok(())
            },
            _ =>{
                Err(Chip8Error::UnknownOpcode(op_code))
            }
        }

    }

    /// Called by the frontend 60 times a second: count both timers down, never below 0.
    pub fn tick_timers(&mut self) {
        
      if(self.delay_timer > 1){
        self.delay_timer -= 1;
      } else{
        self.delay_timer = 0;
      }

      if(self.sound_timer > 1){
        self.sound_timer -= 1;
      } else{
        self.sound_timer = 0;
      }
    
    }

    // ---------------- helpers that are already done for you ----------------

    /// True while the buzzer should sound.
    pub fn is_beeping(&self) -> bool {
        self.sound_timer > 0
    }

    /// The next pseudo-random byte (xorshift32). Use this for Cxkk.
    pub fn random_byte(&mut self) -> u8 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x >> 8) as u8
    }

    /// The screen as text, '#' for a lit pixel and '.' for a dark one. Handy for debugging.
    pub fn display_ascii(&self) -> String {
        let mut out = String::with_capacity((WIDTH + 1) * HEIGHT);
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                out.push(if self.display[y * WIDTH + x] { '#' } else { '.' });
            }
            out.push('\n');
        }
        out
    }
}
