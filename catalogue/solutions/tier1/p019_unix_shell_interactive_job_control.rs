//! Project 19 — Unix Shell & Interactive Job Control (Tokenizer & Pipeline Parser) — Reference Solution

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
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();
    let mut word = String::new();
    let mut has_word = false;

    let flush = |tokens: &mut Vec<ShellToken>, word: &mut String, has_word: &mut bool| {
        if *has_word {
            tokens.push(ShellToken::Word(std::mem::take(word)));
            *has_word = false;
        }
    };

    while let Some(ch) = chars.next() {
        match ch {
            c if c.is_whitespace() => flush(&mut tokens, &mut word, &mut has_word),
            '|' => {
                flush(&mut tokens, &mut word, &mut has_word);
                tokens.push(ShellToken::Pipe);
            }
            '<' => {
                flush(&mut tokens, &mut word, &mut has_word);
                tokens.push(ShellToken::RedirIn);
            }
            '>' => {
                flush(&mut tokens, &mut word, &mut has_word);
                if chars.peek() == Some(&'>') {
                    chars.next();
                    tokens.push(ShellToken::RedirAppend);
                } else {
                    tokens.push(ShellToken::RedirOut);
                }
            }
            '&' => {
                flush(&mut tokens, &mut word, &mut has_word);
                tokens.push(ShellToken::Amp);
            }
            '\'' => {
                has_word = true;
                let mut closed = false;
                for inner in chars.by_ref() {
                    if inner == '\'' {
                        closed = true;
                        break;
                    }
                    word.push(inner);
                }
                if !closed {
                    return Err("unterminated single quote".to_string());
                }
            }
            '"' => {
                has_word = true;
                let mut closed = false;
                while let Some(inner) = chars.next() {
                    if inner == '"' {
                        closed = true;
                        break;
                    } else if inner == '\\' {
                        let esc = chars
                            .next()
                            .ok_or_else(|| "dangling backslash in double quotes".to_string())?;
                        if esc == '"' || esc == '\\' || esc == '$' {
                            word.push(esc);
                        } else {
                            word.push('\\');
                            word.push(esc);
                        }
                    } else {
                        word.push(inner);
                    }
                }
                if !closed {
                    return Err("unterminated double quote".to_string());
                }
            }
            '\\' => {
                has_word = true;
                let esc = chars
                    .next()
                    .ok_or_else(|| "dangling backslash escape".to_string())?;
                word.push(esc);
            }
            other => {
                has_word = true;
                word.push(other);
            }
        }
    }

    flush(&mut tokens, &mut word, &mut has_word);
    Ok(tokens)
}

/// Parses a shell command line into a validated `Pipeline`.
pub fn parse_pipeline(input: &str) -> Result<Pipeline, String> {
    let tokens = tokenize_shell(input)?;
    if tokens.is_empty() {
        return Err("empty command line".to_string());
    }

    let mut commands = Vec::new();
    let mut cur = Command {
        args: Vec::new(),
        redirects: Vec::new(),
    };
    let mut background = false;
    let mut iter = tokens.into_iter().peekable();

    while let Some(tok) = iter.next() {
        match tok {
            ShellToken::Word(w) => cur.args.push(w),
            ShellToken::Pipe => {
                if cur.args.is_empty() {
                    return Err("empty command before '|'".to_string());
                }
                commands.push(cur);
                cur = Command {
                    args: Vec::new(),
                    redirects: Vec::new(),
                };
            }
            ShellToken::RedirIn | ShellToken::RedirOut | ShellToken::RedirAppend => {
                let target = match iter.next() {
                    Some(ShellToken::Word(w)) => w,
                    _ => return Err("missing filename after redirection operator".to_string()),
                };
                let r = match tok {
                    ShellToken::RedirIn => Redirect::Stdin(target),
                    ShellToken::RedirOut => Redirect::Stdout(target),
                    ShellToken::RedirAppend => Redirect::Append(target),
                    _ => unreachable!(),
                };
                cur.redirects.push(r);
            }
            ShellToken::Amp => {
                if iter.peek().is_some() {
                    return Err("'&' is only allowed at the end of a pipeline".to_string());
                }
                background = true;
            }
        }
    }

    if cur.args.is_empty() {
        return Err("empty command in pipeline".to_string());
    }
    commands.push(cur);

    Ok(Pipeline {
        commands,
        background,
    })
}
