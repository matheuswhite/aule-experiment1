#![no_std]
#![no_main]

mod statistics;
mod time_measurement;

use aule::prelude::*;
use cortex_m_rt::entry;
use defmt_rtt as _;
use microbit as mb;
use panic_probe as _;

use defmt::println;
use embedded_alloc::TlsfHeap as Heap;

use crate::{statistics::Statistics, time_measurement::TimeMeasurement};

#[global_allocator]
static HEAP: Heap = Heap::empty();

const HEAP_SIZE: usize = 1024;

#[entry]
fn main() -> ! {
    init_heap();

    let board = mb::Board::take().unwrap();
    let time_mesurement = TimeMeasurement::new(board.TIMER0);
    let mut statistics = Statistics::default();

    let time = Time::continuous(1e-3, 10.0);

    let mut step = Step::default();
    let mut pid = PID::new(40.0, 10.0, 10.00);
    let mut plant: SS<RK4> = Tf::new(&[1.0], &[1.0, 6.0, 11.0, 6.0]).into();

    println!("Starting simulation...");

    for dt in time {
        let input = dt * step.as_block();
        let error = input - plant.last_output();
        let (microseconds, control_signal) = time_mesurement.run(|| error * pid.as_block());
        let _output = control_signal * plant.as_block();

        statistics.record(microseconds);

        println!("time: {}", dt.delta.sim_time().as_secs_f32());
    }

    println!(
        "Time: mean {} us, stddev: {} us",
        statistics.mean(),
        statistics.stddev()
    );

    loop {
        cortex_m::asm::nop();
    }
}

fn init_heap() {
    use core::mem::MaybeUninit;
    static mut HEAP_MEM: [MaybeUninit<u8>; HEAP_SIZE] = [MaybeUninit::uninit(); HEAP_SIZE];
    unsafe { HEAP.init(&raw mut HEAP_MEM as usize, HEAP_SIZE) }
}
