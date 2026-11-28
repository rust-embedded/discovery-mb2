#![no_main]
#![no_std]

use cortex_m_rt::entry;
use embedded_hal::{
    delay::DelayNs,
    digital::{InputPin, OutputPin},
};
use microbit::{
    gpio::{DisplayPins, NUM_COLS, NUM_ROWS},
    hal::{
        gpio::{Output, Pin, PushPull},
        timer::Timer,
    },
    Board,
};
use panic_rtt_target as _;
use rtt_target::rtt_init_print;

/// How many superloop ticks the arrow is on
const ON_TICKS: u16 = 25;

/// How many superloop ticks the arrow is off
const OFF_TICKS: u16 = 75;

#[allow(clippy::upper_case_acronyms)]
type MyLED = Pin<Output<PushPull>>;
type Grid = [[u8; NUM_COLS]; NUM_ROWS];
type Timer0 = Timer<microbit::pac::TIMER0>;

/// Left arrow grid pattern
const LEFT_ARROW: Grid = [
    [0, 0, 1, 0, 0],
    [0, 1, 0, 0, 0],
    [1, 1, 1, 1, 1],
    [0, 1, 0, 0, 0],
    [0, 0, 1, 0, 0],
];

/// Right arrow grid pattern
const RIGHT_ARROW: Grid = [
    [0, 0, 1, 0, 0],
    [0, 0, 0, 1, 0],
    [1, 1, 1, 1, 1],
    [0, 0, 0, 1, 0],
    [0, 0, 1, 0, 0],
];

#[derive(Debug, Clone, Copy)]
/// The state of a blinking arrow with a stored countdown specifying how long it should remain in
/// that state before switching states
enum BlinkState {
    /// The arrow is on for a countdown starting at [`ON_TICKS`]
    On(u16),
    /// The arrow is off for a countdown starting at [`OFF_TICKS`]
    Off(u16),
}

impl BlinkState {
    /// Continue blinking for the specified countdown.
    fn blink(self, display: &mut MyDisplay, timer: &mut Timer0, pattern: Grid) -> Self {
        match self {
            // Arrow is blinking and currently in the On state
            Self::On(countdown) => {
                if countdown == 0 {
                    // Clear the display and switch states to Off for `OFF_TICKS`
                    display.clear();
                    Self::Off(OFF_TICKS)
                } else {
                    // Keep showing the arrow, but reduce the countdown by 1
                    display.show(timer, pattern);
                    Self::On(countdown.max(1) - 1)
                }
            }
            // Arrow is blinking and currently in the Off state
            Self::Off(countdown) => {
                if countdown == 0 {
                    // Show the arrow and switch states to On for `ON_TICKS`
                    display.show(timer, pattern);
                    Self::On(ON_TICKS)
                } else {
                    // Keep the display clear, but reduce the countdown by 1
                    display.clear();
                    Self::Off(countdown.max(1) - 1)
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
/// The arrow direction to display and blink.
enum Direction {
    /// Left arrow
    Left,
    /// Right arrow
    Right,
}

impl From<Direction> for Grid {
    /// Convert arrow direction to 5x5 pattern.
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::Left => LEFT_ARROW,
            Direction::Right => RIGHT_ARROW,
        }
    }
}

impl Direction {
    /// Set the loop state to start blinking based on the direction
    fn start_blinking(self, display: &mut MyDisplay, timer: &mut Timer0) -> LoopState {
        display.show(timer, self.into());

        match self {
            Self::Left => LoopState::ButtonA(BlinkState::On(ON_TICKS)),
            Self::Right => LoopState::ButtonB(BlinkState::On(ON_TICKS)),
        }
    }

    /// Continue blinking in the same direction, or start blinking in a new direction
    fn continue_blinking(
        self,
        loop_state: LoopState,
        display: &mut MyDisplay,
        timer: &mut Timer0,
    ) -> LoopState {
        match self {
            // Button A was pressed, blink the left arrow
            Self::Left => match loop_state {
                LoopState::ButtonA(blink_state) => {
                    // Button A was also pressed last tick, keep blinking the left arrow
                    LoopState::ButtonA(blink_state.blink(display, timer, self.into()))
                }
                // Button A was not pressed last tick, start blinking the left arrow
                _ => self.start_blinking(display, timer),
            },
            // Button B was pressed, blink the right arrow
            Self::Right => match loop_state {
                LoopState::ButtonB(blink_state) => {
                    // Button B was also pressed last tick, keep blinking the right arrow
                    LoopState::ButtonB(blink_state.blink(display, timer, self.into()))
                }
                // Button B was not pressed last tick, start blinking the right arrow
                _ => self.start_blinking(display, timer),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
/// Main superloop state dependent on which button is pressed.
enum LoopState {
    /// No buttons are pressed.
    Idle,
    /// Button A is pressed.
    ButtonA(BlinkState),
    /// Button B is pressed.
    ButtonB(BlinkState),
}

impl LoopState {
    /// One tick of the superloop when a button is pressed.
    fn tick(self, display: &mut MyDisplay, timer: &mut Timer0, direction: Direction) -> Self {
        match self {
            // Initialize blinker in the specified direction with fresh countdown
            Self::Idle => direction.start_blinking(display, timer),
            // Continue blinking arrow in the specified direction
            _ => direction.continue_blinking(self, display, timer),
        }
    }
}

/// Blocking interface to the on-board LED display
///
/// This is adapted from the [`microbit::display::blocking::Display`] struct. It borrows some code
/// from the [`microbit::display::blocking::Display::show`] function to display an image on the 5x5
/// LED display without having to specify a duration.
pub struct MyDisplay {
    /// LED light row lines
    rows: [MyLED; NUM_ROWS],
    /// LED light column lines
    cols: [MyLED; NUM_COLS],
}

impl MyDisplay {
    /// Create and initialise the display driver
    ///
    /// The [`display_pins!`](microbit::display_pins) macro can be used
    /// to create [`DisplayPins`].
    pub fn new(pins: DisplayPins) -> Self {
        let (cols, rows) = pins.degrade();
        MyDisplay { rows, cols }
    }

    /// Clear the display
    pub fn clear(&mut self) {
        for row in &mut self.rows {
            row.set_low().ok();
        }
        for col in &mut self.cols {
            col.set_high().ok();
        }
    }

    /// Display 5x5 image
    pub fn show(&mut self, timer: &mut Timer0, led_matrix: Grid) {
        for (row_line, led_matrix_row) in self.rows.iter_mut().zip(led_matrix.iter()) {
            // Set the row line to high
            row_line.set_high().ok();

            for (col_line, led_matrix_val) in self.cols.iter_mut().zip(led_matrix_row.iter()) {
                if *led_matrix_val > 0 {
                    // Set a column line to low to light up a single led
                    col_line.set_low().ok();
                }
            }

            // Short delay between rows so it looks like all rows are on at once
            timer.delay_ms(1);

            // Turn off each column's light in the row
            for col_line in &mut self.cols {
                col_line.set_high().ok();
            }
            // Turn off the row
            row_line.set_low().ok();
        }
    }
}

#[entry]
fn main() -> ! {
    rtt_init_print!();
    let board = Board::take().unwrap();

    let mut timer: Timer<microbit::pac::TIMER0> = Timer::new(board.TIMER0);
    let mut button_a = board.buttons.button_a;
    let mut button_b = board.buttons.button_b;
    let mut display = MyDisplay::new(board.display_pins);

    let mut loop_state = LoopState::Idle;
    loop {
        let button_a_pressed = button_a.is_low().unwrap();
        let button_b_pressed = button_b.is_low().unwrap();

        // One tick of the superloop
        loop_state = match (button_a_pressed, button_b_pressed, loop_state) {
            // Keep display off when neither or both buttons are pressed
            (false, false, _) | (true, true, _) => {
                display.clear();
                LoopState::Idle
            }
            // Left arrow blinker when only `button_a` is pressed
            (true, false, _) => loop_state.tick(&mut display, &mut timer, Direction::Left),
            // Right arrow blinker when only `button_b` is pressed
            (false, true, _) => loop_state.tick(&mut display, &mut timer, Direction::Right),
        };

        // Short delay between each tick
        timer.delay_ms(10_u32);
    }
}
