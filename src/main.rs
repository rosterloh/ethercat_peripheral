#![no_std]
#![no_main]
// #![feature(type_alias_impl_trait)]
// #![allow(incomplete_features)]
// #![feature(generic_const_exprs)]
// #![feature(async_fn_in_trait)]
// #![feature(array_methods)]
// #![feature(error_in_core)]

use defmt::{error, info, unwrap};
use embassy_embedded_hal::shared_bus::blocking::spi::SpiDeviceWithConfig;
use embassy_executor::Spawner;
use embassy_stm32::dma::NoDma;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::time::{khz, mhz};
use embassy_stm32::usart::Config as usart_config;
use embassy_stm32::{Config as stm32_config, i2c};
use embassy_stm32::{Config, spi};
use embassy_stm32::{bind_interrupts, peripherals, usart};
use embassy_time::{Duration, Ticker, Timer, block_for};
use rand_core::le;

use ethercat_peripheral::config::{ActuatorConfig, LAN9252Config};
use ethercat_peripheral::{
    Irqs, SHARED_MEMORY, config, ethercat, ethercat::EthercatConfig, state_machine::device_state,
    utils, utils::flash,
};

use core::cell::RefCell;
use embassy_stm32::flash::Flash;
use embassy_stm32::peripherals::FLASH;
use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::NoopRawMutex;

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    info!("==== EtherCAT Peripheral ====");
    info!("Git commit: {:?}", config::GIT_HASH);

    // 440MHz (without HSE)
    let mut stm32_conf = stm32_config::default();
    {
        use embassy_stm32::rcc::*;
        stm32_conf.rcc.hsi = Some(HSIPrescaler::DIV1); // HSIState = RCC_HSI_DIV1
        stm32_conf.rcc.csi = true; // CSIState = RCC_CSI_ON;
        // stm32_conf.rcc.hse = Som(Hse{Hertz::mhz(48), HseMode::Oscillator}); //TODO hse external clock might be more accurate
        stm32_conf.rcc.pll1 = Some(Pll {
            // source: PllSource::HSI
            source: PllSource::CSI, // PLLSource = RCC_PLLSOURCE_CSI

            prediv: PllPreDiv::DIV1,  // PLLM = 1;
            mul: PllMul::MUL220,      // PLLN = 220
            divp: Some(PllDiv::DIV2), // PLLP = 2;
            divq: Some(PllDiv::DIV5), // PLLQ = 5;
            divr: Some(PllDiv::DIV5), // PLLR = 5;
        });
        stm32_conf.rcc.pll2 = Some(Pll {
            source: PllSource::CSI,
            prediv: PllPreDiv::DIV1,  // PLLM = 1;
            mul: PllMul::MUL220,      // PLLN = 220
            divp: Some(PllDiv::DIV2), // PLLP = 2;
            divq: Some(PllDiv::DIV5), // PLLQ = 5;
            divr: Some(PllDiv::DIV5), // PLLR = 5;
        });
        stm32_conf.rcc.sys = Sysclk::PLL1_P; // 440 Mhz
        stm32_conf.rcc.ahb_pre = AHBPrescaler::DIV2; // 220 Mhz
        stm32_conf.rcc.apb1_pre = APBPrescaler::DIV2; // 110 Mhz
        stm32_conf.rcc.apb2_pre = APBPrescaler::DIV2; // 110 Mhz
        stm32_conf.rcc.apb3_pre = APBPrescaler::DIV2; // 110 Mhz
        stm32_conf.rcc.apb4_pre = APBPrescaler::DIV2; // 110 Mhz
        stm32_conf.rcc.voltage_scale = VoltageScale::Scale0;
    }

    let mut p = embassy_stm32::init(stm32_conf);

    // set the default values into the memory
    let mut board_id = 1;

    // write the hardware zeros and the board id to the shared memory
    {
        let mut shared_memory = SHARED_MEMORY.lock().await;
        shared_memory.set_board_id(board_id);
    }

    // let actuator_config = ActuatorConfig {};
    // unwrap!(spawner.spawn(motor_control::task::control_loop(actuator_config)));

    // SPI for Ethercat LAN9252
    #[cfg(feature = "ethercat")]
    {
        let mut lan9252_spi_config = spi::Config::default();
        lan9252_spi_config.frequency = mhz(25);
        lan9252_spi_config.mode = spi::MODE_0;

        let ethconfig: LAN9252Config = EthercatConfig {
            peri: p.SPI3,
            sck: p.PC10,
            mosi: p.PB2,
            miso: p.PC11,
            cs: p.PD0,
        };

        // task for the ethercat communication
        // implementing:
        //  - PDO communication
        //  -  Mailbox communication
        //      - SDO communication
        //      - FoE communication for firmware update
        unwrap!(spawner.spawn(ethercat::task::messsage_handler(
            ethconfig,
            lan9252_spi_config,
            p.FLASH
        )));
    }

    // Prepare and spawn the main task
    let mut led_debug = Output::new(p.PC9, Level::High, Speed::Low);
    let mut led_error = Output::new(p.PC8, Level::High, Speed::Low);
    led_error.set_low();
    led_debug.set_low();

    // the blinking is happening each 500ms
    // this number of blinks indicates the state of the board
    // as well as the color of the blinking
    //
    // state            | green         | red
    // -----------------|---------------|------
    // init             | blinks        | blinks
    // preop            | solid         | off
    // preop  + warning | solid         | blinks
    // op               | solid         | off
    // op  + warning    | solid         | blinks
    // fault            | off           | solid
    // fault_reaction   | off           | blinks
    // quick_stop       | solid         | solid
    //
    // TODO implement the blinking patterns to indicate different error states

    enum LedState {
        Off,
        Solid,
        Blink,
    }

    let mut red = LedState::Off; // 0 = off, 1 = solid, 2 = blink
    let mut green = LedState::Off; // 0 = off, 1 = solid, 2 = blink

    loop {
        let device_state = { SHARED_MEMORY.lock().await.get_device_state() };

        // determine the state of the leds
        if device_state.is_fault() {
            red = LedState::Solid;
            green = LedState::Off;
        } else if device_state.is_fault_reaction_state() {
            red = LedState::Blink;
            green = LedState::Off;
        } else if device_state.is_quick_stop_active() {
            red = LedState::Solid;
            green = LedState::Solid;
        } else if device_state.is_init() {
            red = LedState::Blink;
            green = LedState::Blink;
        } else if device_state.is_preoperation_state() || device_state.is_operation_enabled() {
            if device_state.is_warning() {
                red = LedState::Blink;
                green = LedState::Solid;
            } else {
                red = LedState::Off;
                green = LedState::Solid;
            }
        } else {
            red = LedState::Off;
            green = LedState::Off;
        }

        // set the leds
        match red {
            LedState::Off => led_error.set_low(),
            LedState::Solid => led_error.set_high(),
            LedState::Blink => led_error.toggle(),
        }

        match green {
            LedState::Off => led_debug.set_low(),
            LedState::Solid => led_debug.set_high(),
            LedState::Blink => led_debug.toggle(),
        }

        Timer::after(Duration::from_millis(500)).await;
    }
}
