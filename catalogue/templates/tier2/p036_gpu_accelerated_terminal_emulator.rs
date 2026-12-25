//! Project 36: GPU-Accelerated Terminal Emulator
//!
//! Implement a VT100/ANSI escape-sequence state machine parsing printable
//! bytes, C0 controls, CSI sequences (`ESC [ params final`), and OSC strings
//! (`ESC ] ... BEL` or `ESC \`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Ground,
    Escape,
    CsiEntry,
    CsiParam,
    Osc,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Print(char),
    Execute(u8),
    CsiDispatch { params: Vec<u16>, final_byte: u8 },
}

#[derive(Debug, Clone)]
pub struct AnsiParser {
    state: State,
    params: Vec<u16>,
    current_param: u16,
    has_param: bool,
    osc_esc: bool,
}

impl Default for AnsiParser {
    fn default() -> Self {
        Self::new()
    }
}

impl AnsiParser {
    pub fn new() -> Self {
        todo!()
    }

    pub fn state(&self) -> State {
        todo!()
    }

    pub fn advance(&mut self, byte: u8) -> Option<Action> {
        todo!()
    }

    pub fn parse_slice(&mut self, bytes: &[u8]) -> Vec<Action> {
        todo!()
    }
}
