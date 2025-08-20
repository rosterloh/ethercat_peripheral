# Configuration crate of the project

This crate contains the configuration of the project. It is used to store the configuration of the different crates and to provide a common interface to access the configuration parameters.


## Flash memory configuration

Flash memory is configured, written and read using the `FlashManager` struct.
While the `FlashData` contains the data that is stored in the flash memory. The `FlashData` struct has the following fields:
```rust
board_id: u32, // dynamixel id of the board
sensor_offset: [f32; N_AXIS], // sensor offset values (2 values for orbit2d and 3 for orbit3d)
```
This structure can be easily extended in the future to store more data in the flash memory.

For the moment all the data is stored to a fixed location:
```rust
// the address of the 5th sector of the flash memory
// it can be any other sector that is not used by the program
const ADDR: u32 = 5*128*1024; // This is the offset into bank 1
```


## Global configuration

In addition to the configuration structures, it has several safety thresholds that are used to determine the safety status of the board. The safety thresholds are as follows:
```rust
// maximal temperature limits for the motor and the boards
// high temperature state - only warning
pub const HIGH_TEMP: f32 = 65.0;
// maximal motor temperature - error state if above
pub const MAX_MOTOR_TEMP: f32 = 75.0;
// maximal board temperature - error state if above
pub const MAX_BOARD_TEMP: f32 = 100.0;

// minimal bus voltage - error state if below
pub const MIN_BUS_VOLTAGE: f32 = 10.0;
```