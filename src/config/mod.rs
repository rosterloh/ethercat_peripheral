// use embassy_stm32::dma::NoDma;
use embassy_stm32::peripherals as p;
// use embassy_stm32::usart::Uart;

// maximal time without the watchdog update - error state if above
pub const MAX_WATCHDOG_DOWN_TIME_MS: u64 = 100; // in milliseconds

// maximal timeout that is allowed for communication with the motor controller
// after this time, the communication is considered as failed and the operation is stopped
pub const MAX_COMMUNICATION_DOWN_TIME: u32 = 3; // in sec

pub type LAN9252Config = EthercatConfig<p::SPI3, p::PC10, p::PB2, p::PC11, p::PD0>;

use crate::ethercat::EthercatConfig;

// from build.rs (should contain GIT_HASH)
include!(concat!(env!("OUT_DIR"), "/constants.rs"));

pub struct DeviceConfig {}
