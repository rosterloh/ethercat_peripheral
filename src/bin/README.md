# Simple programs testing/using the library

This directory contains simple programs that test or use the library. They are used to test the library and to provide examples of how to use the library and test the hardware.

## Testing Programs

Testing programs are used to test the library and the hardware, they avoid having to launch the full project to test a specific part of the library or the hardware.

Testing the motor control on one motor - connected to the `B` port
- `test_MotorControl.rs`  - Do a sine wave with the motor on the `B` port

## Bench Programs

Bench programs are intended to be run for hardware testing on the benchtop setup to verify the hardware is working correctly. As well as to configure the hardware.

### Test the motor in torque mode (verify the motor is working correctly)

Verify that the motor has not too much vibration when it is not moving.
Testing the motor in torque mode with 500mA target. 
- `bench_MotorTest.rs`

## Running the programs

```bash
cargo run --release --features <board version> --bin <program_name>
```

Make sure to select the correct board version for the program you are running using the `--features` flag. See the list of board versions in the `Cargo.toml` file or in the docs [see the main README](../../README.md).

For example
```sh
DEFMT_LOG=info cargo run --release --features ethercat --bin test_MotorControl
```