//! Project 36: GPU-Accelerated Terminal Emulator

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
        Self {
            state: State::Ground,
            params: Vec::new(),
            current_param: 0,
            has_param: false,
            osc_esc: false,
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    fn clear_params(&mut self) {
        self.params.clear();
        self.current_param = 0;
        self.has_param = false;
    }

    fn push_param(&mut self) {
        self.params.push(self.current_param);
        self.current_param = 0;
        self.has_param = false;
    }

    pub fn advance(&mut self, byte: u8) -> Option<Action> {
        match self.state {
            State::Ground => match byte {
                0x1B => {
                    self.state = State::Escape;
                    None
                }
                0x00..=0x1F | 0x7F => Some(Action::Execute(byte)),
                b => Some(Action::Print(b as char)),
            },
            State::Escape => match byte {
                b'[' => {
                    self.clear_params();
                    self.state = State::CsiEntry;
                    None
                }
                b']' => {
                    self.osc_esc = false;
                    self.state = State::Osc;
                    None
                }
                0x1B => None,
                _ => {
                    self.state = State::Ground;
                    None
                }
            },
            State::CsiEntry | State::CsiParam => match byte {
                b'0'..=b'9' => {
                    self.state = State::CsiParam;
                    self.has_param = true;
                    self.current_param = self
                        .current_param
                        .saturating_mul(10)
                        .saturating_add(u16::from(byte - b'0'));
                    None
                }
                b';' => {
                    self.state = State::CsiParam;
                    self.push_param();
                    None
                }
                0x40..=0x7E => {
                    if self.has_param || !self.params.is_empty() {
                        self.push_param();
                    }
                    let params = std::mem::take(&mut self.params);
                    self.clear_params();
                    self.state = State::Ground;
                    Some(Action::CsiDispatch {
                        params,
                        final_byte: byte,
                    })
                }
                0x1B => {
                    self.clear_params();
                    self.state = State::Escape;
                    None
                }
                _ => None,
            },
            State::Osc => {
                if byte == 0x07 {
                    self.osc_esc = false;
                    self.state = State::Ground;
                } else if self.osc_esc && byte == b'\\' {
                    self.osc_esc = false;
                    self.state = State::Ground;
                } else {
                    self.osc_esc = byte == 0x1B;
                }
                None
            }
        }
    }

    pub fn parse_slice(&mut self, bytes: &[u8]) -> Vec<Action> {
        bytes.iter().filter_map(|&b| self.advance(b)).collect()
    }
}
