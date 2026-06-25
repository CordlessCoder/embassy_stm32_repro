#![no_std]
#![no_main]
use embassy_executor::Spawner;
use embassy_stm32::Config;
use embassy_time::{Duration, Ticker};
use {defmt_rtt as _, panic_probe as _};
use defmt::println;

#[embassy_executor::main(
    executor = "embassy_stm32::executor::Executor",
    entry = "cortex_m_rt::entry"
)]
async fn main(_spawner: Spawner) {
    embassy_stm32::init(Config::default());

    println!("Start");
    let mut ticker = Ticker::every(Duration::from_millis(100));
    defmt::flush();
    loop {
        println!("Tick!");
        defmt::flush();
        ticker.next().await;
    }
}
