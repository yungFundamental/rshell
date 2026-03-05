pub struct Command {
    pub command: String,
    pub arguments: Vec<String>,
}

pub struct Pipeline {
    pub commands: Vec<Command>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExitStatus(pub i32);

impl ExitStatus {
    pub const SUCCESS: Self = ExitStatus(0);
    pub const FAILURE: Self = ExitStatus(1);
    pub fn is_success(&self) -> bool {
        self.0 == 0
    }
}
