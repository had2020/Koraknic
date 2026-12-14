#[repr(u16)]
pub enum VMType {
    OneInsturctionArenaCycler = 0b0000_0000_0000_1111,
    OneInstructionRegCycler = 0b0000_0000_1111_0000,
    LimitedStack = 0b0000_1111_0000_0000,
    MISC = 0b1111_0000_0000_0000,
}

#[derive(Debug, PartialEq)]
#[repr(u8)]
pub enum VMState {
    Offline = 0b0,
    Empty = 0b1,
    Running = 0b11,
    Full = 0b111,
    Unsupported = 0b1111,
}

pub struct RunnerStates {
    data: u16,
}

impl RunnerStates {
    pub fn new() -> Self {
        Self { data: 0 }
    }

    pub fn set_vm_state(&mut self, runner_type: VMType, runner_state: VMState) {
        let cln: u16 = runner_state as u16;
        self.data |= (cln | (cln << 4) | (cln << 8) | (cln << 12)) & runner_type as u16;
    }

    pub fn get_vm_state(self, runner_type: VMType) -> VMState {
        let raw = (self.data & (runner_type as u16)).count_ones() as u8;
        match raw {
            0 => return VMState::Offline,
            1 => return VMState::Empty,
            2 => return VMState::Running,
            3 => return VMState::Full,
            4 => return VMState::Unsupported,
            _ => unsafe {
                std::hint::unreachable_unchecked();
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_state_is_offline() {
        let runner = RunnerStates::new();
        assert_eq!(runner.get_vm_state(VMType::MISC), VMState::Offline);
    }

    #[test]
    fn test_set_and_get_misc_full_state() {
        let mut runner = RunnerStates::new();
        runner.set_vm_state(VMType::MISC, VMState::Full);
        assert_eq!(runner.get_vm_state(VMType::MISC), VMState::Full);
    }

    #[test]
    fn test_set_and_get_stack_unsupported_state() {
        let mut runner = RunnerStates::new();
        runner.set_vm_state(VMType::LimitedStack, VMState::Unsupported);
        let state = runner.get_vm_state(VMType::LimitedStack);
        assert_eq!(state, VMState::Unsupported);
    }

    #[test]
    fn test_type_isolation() {
        let mut runner = RunnerStates::new();
        runner.set_vm_state(VMType::MISC, VMState::Full);
        assert_eq!(runner.get_vm_state(VMType::LimitedStack), VMState::Offline);
    }

    #[test]
    fn test_set_and_get_reg_cycler_empty() {
        let mut runner = RunnerStates::new();
        runner.set_vm_state(VMType::OneInstructionRegCycler, VMState::Empty);
        assert_eq!(
            runner.get_vm_state(VMType::OneInstructionRegCycler),
            VMState::Empty
        );
    }

    #[test]
    fn test_set_and_get_arena_cycler_running() {
        let mut runner = RunnerStates::new();
        runner.set_vm_state(VMType::OneInsturctionArenaCycler, VMState::Running);
        assert_eq!(
            runner.get_vm_state(VMType::OneInsturctionArenaCycler),
            VMState::Running
        );
    }
}
