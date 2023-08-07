#![deny(unsafe_code)]
#![no_main]
#![no_std]

use cortex_m_rt::entry;
use microbit::{
    board::Board,
    display::blocking::Display,
    hal::{prelude::*, Timer, timer},
};use rtt_target::{rtt_init_print, rprintln};
use panic_rtt_target as _;

const HEART_BITMAPS: [[[u8; 5]; 5]; 5] = [
    [
        [0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0],
        [0, 0, 1, 0, 0],
        [0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0],
    ],
    [
        [0, 0, 0, 0, 0],
        [0, 1, 1, 1, 0],
        [0, 1, 1, 1, 0],
        [0, 0, 1, 0, 0],
        [0, 0, 0, 0, 0],
    ],
    [
        [0, 1, 0, 1, 0],
        [1, 1, 1, 1, 1],
        [1, 1, 1, 1, 1],
        [0, 1, 1, 1, 0],
        [0, 0, 1, 0, 0],
    ],
    [
        [0, 1, 0, 1, 0],
        [1, 1, 1, 1, 1],
        [1, 1, 0, 1, 1],
        [0, 1, 1, 1, 0],
        [0, 0, 1, 0, 0],
    ],
    [
        [0, 1, 0, 1, 0],
        [1, 0, 0, 0, 1],
        [1, 0, 0, 0, 1],
        [0, 1, 0, 1, 0],
        [0, 0, 1, 0, 0],
    ]
];

#[entry]
fn main() -> ! {
    rtt_init_print!();
    let board = Board::take().unwrap();
    
    let mut display = Display::new(board.display_pins);
    let mut timer = Timer::new(board.TIMER0);

    loop {
        let button_a_pressed = board.buttons.button_a.is_low().unwrap();
        let button_b_pressed = board.buttons.button_b.is_low().unwrap();
        if button_a_pressed || button_b_pressed {
            display_heart(&mut display, &mut timer)
        }
    }
}

fn display_heart(display: &mut Display, timer: &mut Timer<impl timer::Instance>) {
    display.show(timer, HEART_BITMAPS[0], 150);
    display.show(timer, HEART_BITMAPS[1], 150);
    display.show(timer, HEART_BITMAPS[2], 2000);
    display.show(timer, HEART_BITMAPS[3], 150);
    display.show(timer, HEART_BITMAPS[4], 150);



}