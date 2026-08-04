#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Instruction(String),
    Register(String),
    Immediate(i32),
    LabelDef(String),
    LabelRef(String),
    Directive(String),
    StringLiteral(String),
    Comma,
    OpenParen,
    CloseParen,
}

pub struct Lexer<'a> {
    chars: std::str::Chars<'a>,
    current_char: Option<char>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut chars: std::str::Chars<'_> = input.chars();
        let current_char: Option<char> = chars.next();

        Lexer {
            chars,
            current_char,
        }
    }

    fn advance(&mut self) {
        self.current_char = self.chars.next();
    }

    pub fn next_token(&mut self) -> Option<Token> {
        self.skip_whitespace_and_comments();

        if let Some(c) = self.current_char {
            match c {
                ',' => {
                    self.advance();
                    return Some(Token::Comma);
                }
                '(' => {
                    self.advance();
                    return Some(Token::OpenParen);
                }
                ')' => {
                    self.advance();
                    return Some(Token::CloseParen);
                }
                '-' | '0'..='9' => {
                    return Some(self.consume_number());
                }
                '"' => {
                    return Some(self.consume_string());
                }
                'a'..='z' | 'A'..='Z' | '_' | '.' => {
                    return Some(self.consume_word());
                }
                _ => panic!("Unexpected character: {}", c),
            }
        }

        None
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            if let Some(c) = self.current_char {
                if c.is_whitespace() {
                    self.advance();
                } else if c == '#' {
                    while let Some(comment_char) = self.current_char {
                        self.advance();
                        if comment_char == '\n' {
                            break;
                        }
                    }
                } else {
                    // Not whitespace or comment
                    break;
                }
            } else {
                // EOF
                break;
            }
        }
    }

    fn consume_number(&mut self) -> Token {
        let mut num_str = String::new();

        // Negative sign
        if let Some('-') = self.current_char {
            num_str.push('-');
            self.advance();
        }

        // 0x
        let mut is_hex = false;
        if let Some('0') = self.current_char {
            num_str.push('0');
            self.advance();
            if let Some('x') | Some('X') = self.current_char {
                num_str.push(self.current_char.unwrap());
                is_hex = true;
                self.advance();
            }
        }

        // Digits
        while let Some(c) = self.current_char {
            if is_hex && c.is_ascii_hexdigit() {
                num_str.push(c);
                self.advance();
            } else if !is_hex && c.is_ascii_digit() {
                num_str.push(c);
                self.advance();
            } else {
                break;
            }
        }

        // i32 parsing
        let val: i32 = if is_hex {
            if num_str.starts_with('-') {
                let clean_hex = format!("-{}", &num_str[3..]);
                i32::from_str_radix(&clean_hex, 16)
                    .unwrap_or_else(|_| panic!("Invalid hex number: {}", num_str))
            } else {
                u32::from_str_radix(&num_str[2..], 16)
                    .map(|v| v as i32)
                    .unwrap_or_else(|_| panic!("Invalid hex number: {}", num_str))
            }
        } else {
            num_str
                .parse::<i32>()
                .unwrap_or_else(|_| panic!("Invalid decimal number: {}", num_str))
        };

        Token::Immediate(val)
    }

    fn consume_word(&mut self) -> Token {
        let mut word = String::new();

        while let Some(c) = self.current_char {
            if c.is_alphanumeric() || c == '_' || c == '.' {
                word.push(c);
                self.advance();
            } else {
                break;
            }
        }

        // Word classification

        // Label definition
        if let Some(':') = self.current_char {
            self.advance();
            return Token::LabelDef(word);
        }

        // Directive
        if word.starts_with('.') {
            return Token::Directive(word);
        }

        // Register
        if Self::is_register(&word) {
            return Token::Register(word);
        }

        // Instruction
        if Self::is_instruction(&word) {
            return Token::Instruction(word);
        }

        // Label referecence
        Token::LabelRef(word)
    }

    fn consume_string(&mut self) -> Token {
        self.advance(); // Skip "
        let mut string = String::new();
        let mut terminated = false;
        while let Some(c) = self.current_char {
            if c == '"' {
                self.advance();
                terminated = true;
                break;
            }
            if c == '\\' {
                self.advance();
                match self.current_char {
                    Some('n') => string.push('\n'),
                    Some('t') => string.push('\t'),
                    Some('\\') => string.push('\\'),
                    Some('"') => string.push('"'),
                    Some('r') => string.push('\r'),
                    Some('0') => string.push('\0'),
                    Some(other) => {
                        string.push('\\');
                        string.push(other);
                    }
                    None => panic!("Unterminated string literal: Unterminated escape sequence"),
                }
            } else {
                string.push(c);
            }
            self.advance();
        }
        if !terminated {
            panic!("Unterminated string literal");
        }
        Token::StringLiteral(string)
    }

    fn is_register(name: &str) -> bool {
        let abi_names = [
            "zero", "ra", "sp", "gp", "tp", "t0", "t1", "t2", "s0", "fp", "s1", "a0", "a1", "a2",
            "a3", "a4", "a5", "a6", "a7", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "s10",
            "s11", "t3", "t4", "t5", "t6",
        ];

        if abi_names.contains(&name) {
            return true;
        }

        // Check for x0-x31
        if name.starts_with('x') {
            if let Ok(num) = name[1..].parse::<u32>() {
                return num <= 31;
            }
        }
        false
    }

    fn is_instruction(name: &str) -> bool {
        let instructions = [
            "add", "sub", "sll", "slt", "sltu", "xor", "srl", "sra", "or", "and", "addi", "slti",
            "sltiu", "xori", "ori", "andi", "slli", "srli", "srai", "lb", "lh", "lw", "lbu", "lhu",
            "jalr", "sb", "sh", "sw", "beq", "bne", "blt", "bge", "bltu", "bgeu", "jal", "lui",
            "auipc", "ecall", "ebreak", "mul", "mulh", "mulhsu", "mulhu", "div", "divu", "rem",
            "remu", "nop", "mv", "ret", "j", "li", "la", "jr", "ble", "bgt", "bgtu", "bnez", "beqz",
        ];

        instructions.contains(&name)
    }
}
