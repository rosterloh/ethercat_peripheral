use crate::config;

use crate::state_machine::cia402_state_machine::{CiA402State, CiA402StateMachine};

use super::CiA402Command;

#[derive(PartialEq, Clone, Copy)]
pub struct DeviceState {
    pub state_machine: CiA402StateMachine,
    // pub motor_error_flags: [u16; config::N_AXIS],
    // pub homing_error_flags: u16,
}

impl DeviceState {
    pub const fn default() -> Self {
        Self {
            state_machine: CiA402StateMachine::default(),
            // motor_error_flags: [MotorErrorFlag::None as u16; config::N_AXIS],
            // homing_error_flags: HomingErrorFlag::None as u16,
        }
    }
}

impl DeviceState {
    pub fn new() -> Self {
        DeviceState {
            state_machine: CiA402StateMachine::new(),
            // motor_error_flags: [MotorErrorFlag::None as u16; config::N_AXIS],
            // homing_error_flags: HomingErrorFlag::None as u16,
        }
    }

    pub fn set_init_state(&mut self) {
        self.state_machine
            .set_state(CiA402State::NotReadyToSwitchOn);
    }

    pub fn notify_init_success(&mut self) {
        self.state_machine.set_state(CiA402State::SwitchOnDisabled);
    }

    pub fn set_fault_state(&mut self) {
        if self.state_machine.state == CiA402State::NotReadyToSwitchOn
            || self.state_machine.state == CiA402State::Fault
        {
            self.state_machine.set_state(CiA402State::Fault);
        } else {
            self.state_machine
                .set_state(CiA402State::FaultReactionActive);
        }
    }

    pub fn set_warning_state(&mut self) {
        self.state_machine.set_warning_state();
    }

    pub fn clear_warning_state(&mut self) {
        self.state_machine.clear_warning_state();
    }

    pub fn is_preoperation_state(&self) -> bool {
        self.state_machine.state == CiA402State::SwitchOnDisabled
            || self.state_machine.state == CiA402State::ReadyToSwitchOn
            || self.state_machine.state == CiA402State::SwitchedOn
    }

    pub fn is_operation_enabled(&self) -> bool {
        self.state_machine.state == CiA402State::OperationEnabled
    }

    pub fn is_init(&self) -> bool {
        self.state_machine.state == CiA402State::NotReadyToSwitchOn
    }

    pub fn is_fault(&self) -> bool {
        self.state_machine.state == CiA402State::Fault
    }

    // reaction state to a fault being triggered
    pub fn is_fault_reaction_state(&self) -> bool {
        self.state_machine.state == CiA402State::FaultReactionActive
    }

    // after the fault reaction is done, we go back to the fault state
    pub fn notify_fault_reaction_done(&mut self) {
        self.state_machine.set_state(CiA402State::Fault);
    }

    // reaction state to a quick stop
    pub fn is_quick_stop_active(&self) -> bool {
        self.state_machine.state == CiA402State::QuickStopActive
    }

    // after the quick stop is done, we go back to the switch on disabled state
    pub fn notify_quick_stop_done(&mut self) {
        self.state_machine.set_state(CiA402State::SwitchOnDisabled);
    }

    pub fn is_warning(&self) -> bool {
        self.state_machine.warning_active
    }
}
