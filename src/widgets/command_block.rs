//! CommandBlock widget.

/// Render command + output in a block.
pub struct CommandBlock {
    pub command: String,
    pub output: String,
    pub exit_code: i32,
}

impl CommandBlock {
    pub fn new(command: &str) -> Self {
        Self {
            command: command.to_string(),
            output: String::new(),
            exit_code: 0,
        }
    }

    pub fn output(mut self, output: &str) -> Self {
        self.output = output.to_string();
        self
    }

    pub fn exit_code(mut self, code: i32) -> Self {
        self.exit_code = code;
        self
    }

    pub fn render(&self) -> String {
        format!(
            "$ {}\n{}\n[exit {}]",
            self.command, self.output, self.exit_code
        )
    }
}
