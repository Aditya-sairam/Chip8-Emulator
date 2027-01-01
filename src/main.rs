// Part E: this is where the window, keyboard and timing live.
// The emulator core (src/lib.rs) must never import anything from here.
use chip8_core::Chip8;
use std::{fs, io, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
use minifb:: {Key, Window, WindowOptions};
use std::env;
use std::process;


const WIDTH:usize = 640;
const HEIGHT:usize = 320;
fn main() -> io::Result<()> {
    

   let Some(arg) = env::args().nth(1) else{
    eprintln!("The rom file path is missing!");
    process::exit(1);
   };

    let mut buffer = vec![];
    
    let mut window = Window::new(
        "minifb Example - ESC to exit",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    ).unwrap(); 
    window.set_target_fps(60);


    let mut chip = Chip8::new();
    let rom_bytes : Vec<u8> = fs::read(arg)?;
    let _ = chip.load_rom(&rom_bytes);
    
    while window.is_open() && !window.is_key_down(Key::Escape) {
       window.get_keys_pressed(minifb::KeyRepeat::No).iter().for_each(|key| {
        match key {
            Key::Key1 => {
                chip.keys[1] = true;
            }
            Key::Key2 => {
                chip.keys[2] = true;
            }
            Key::Key3 => {
                chip.keys[3] = true;
            }
            Key::Key4 => {
                chip.keys[12] = true;
            }
            Key::Q => {
                chip.keys[4] = true;
            }
            Key::W => {
                chip.keys[5] = true;
            }
            Key::E => {
                chip.keys[6] = true;
            }
            Key::R => {
                chip.keys[13] = true;
            }
            Key::A => {
                chip.keys[7] = true;
            }
            Key::S => {
                chip.keys[8] = true;
            }
            Key::D => {
                chip.keys[9] = true;
            }
            Key::F => {
                chip.keys[14] = true;
            }
            Key::Z => {
                chip.keys[10] = true;
            }
            Key::X => {
                chip.keys[0] = true;
            }
            Key::C => {
                chip.keys[11] = true;
            }
            Key::V => {
                chip.keys[15] = true;
            }
            _ => {
                
            }
        }
       });
       for _ in 0..10{
        match chip.step() {
            Ok(_) => {},
            Err(e) => {
                eprintln!("The following error occured during the step execution: {:?}",e);
                eprintln!("The pc points at: {}",chip.pc);
            }
        }
       }   
       chip.tick_timers();
        buffer = chip.display.iter().map(|&is_on| if is_on {0x00FFFFFF } else {0x0}).collect();
        window.update_with_buffer(&buffer, 64, 32).unwrap();
    }
    Ok(())

}
