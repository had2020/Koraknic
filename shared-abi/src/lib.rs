#[repr(u16)]
pub enum VMType {
    OneInsturctionArenaCycler = 0b0000_0000_0000_1111,
    OneInstructionRegCycler = 0b0000_0000_1111_0000,
    LimitedStack = 0b0000_1111_0000_0000,
    MISC = 0b1111_0000_0000_0000,
}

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
    pub fn set_vm_state(mut self, runner_type: VMType, runner_state: VMState) {
        let cln: u16 = runner_state as u16;
        self.data |= (cln | (cln << 4) | (cln << 8) | (cln << 12)) & runner_type as u16;
    }

    pub fn get_vm_state(self, runner_type: VMType) -> VMState {
        let raw = (self.data & (runner_type as u16)).count_ones() as u8;
        unsafe { return std::mem::transmute(raw) }
    }
}
