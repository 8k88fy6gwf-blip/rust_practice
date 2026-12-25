//! Project 19 — Unix Shell & Interactive Job Control (Tokenizer & Pipeline Parser)
//!
//! POSIX-style shell lexer and pipeline parser handling single/double quotes,
//! backslash escapes, pipes (`|`), redirections (`<`, `>`, `>>`), and `&`.

/// I/O redirection attached to a single command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Redirect {
    Stdin(String),
    Stdout(String),
    Append(String),
}

/// A single parsed command with arguments and optional redirections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub args: Vec<String>,
    pub redirects: Vec<Redirect>,
}

/// A pipeline of one or more commands connected by `|`, optionally backgrounded with `&`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pipeline {
    pub commands: Vec<Command>,
    pub background: bool,
}

/// Low-level shell token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellToken {
    Word(String),
    Pipe,
    RedirIn,
    RedirOut,
    RedirAppend,
    Amp,
}

/// Tokenizes a shell command line respecting `'...'`, `"..."`, and `\` escapes.
pub fn tokenize_shell(input: &str) -> Result<Vec<ShellToken>, String> {
    todo!("scan words and operators handling single/double quotes and backslash escaping")
}

/// Parses a shell command line into a validated `Pipeline`.
pub fn parse_pipeline(input: &str) -> Result<Pipeline, String> {
    todo!("tokenize_shell then group commands separated by | with redirects and optional trailing &")
}
