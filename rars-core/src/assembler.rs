use crate::encoders::{
    encode_b_type, encode_i_type, encode_j_type, encode_r_type, encode_s_type, encode_u_type,
    get_immediate_value, get_register_number,
};
use crate::lexer::{Lexer, Token};
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

#[derive(Clone)]
#[wasm_bindgen]
pub struct InstructionCode {
    breakpoint: bool,
    address: u32,
    instruction: u32,
    basic_hex: String,
    basic_dec: String,
}

#[wasm_bindgen]
impl InstructionCode {
    #[wasm_bindgen(getter)]
    pub fn breakpoint(&self) -> bool {
        self.breakpoint
    }
    #[wasm_bindgen(getter)]
    pub fn address(&self) -> u32 {
        self.address
    }
    #[wasm_bindgen(getter)]
    pub fn instruction(&self) -> u32 {
        self.instruction
    }
    #[wasm_bindgen(getter)]
    pub fn basic_hex(&self) -> String {
        self.basic_hex.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn basic_dec(&self) -> String {
        self.basic_dec.clone()
    }
}

#[wasm_bindgen]
pub struct AssembledProgram {
    code: Vec<InstructionCode>,
    data: Vec<u8>,
}

#[wasm_bindgen]
impl AssembledProgram {
    // JavaScript can access program.code and program.data!
    #[wasm_bindgen(getter)]
    pub fn code(&self) -> Vec<InstructionCode> {
        self.code.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn data(&self) -> Vec<u8> {
        self.data.clone()
    }
}

#[wasm_bindgen]
pub fn assemble(source: &str) -> Result<AssembledProgram, String> {
    #[derive(PartialEq)]
    enum Section {
        Text,
        Data,
    }
    let mut current_section = Section::Text; // Standard default in RISC-V
    let mut text_address: u32 = 0x00000; // Code starts at 0x0 (or 0x00400000)
    let mut data_address: u32 = 0x10000;
    let mut data_bytes: Vec<u8> = Vec::new();

    let mut lexer: Lexer<'_> = Lexer::new(source);
    let mut tokens: Vec<Token> = Vec::new();

    while let Some(token) = lexer.next_token() {
        tokens.push(token);
    }

    let mut symbol_table: HashMap<String, u32> = HashMap::new();
    let mut tokens_iter = tokens.iter();

    while let Some(token) = tokens_iter.next() {
        match token {
            Token::Directive(d) => match d.as_str() {
                ".text" => current_section = Section::Text,
                ".data" => current_section = Section::Data,
                ".asciz" | ".string" => {
                    if let Some(Token::StringLiteral(s)) = tokens_iter.next() {
                        if current_section == Section::Data {
                            data_address += (s.len() as u32) + 1; // +1 for null terminator '\0'
                            data_bytes.extend(s.bytes());
                            data_bytes.push(0x00);
                        }
                    }
                }
                ".space" => {
                    if let Some(Token::Immediate(bytes)) = tokens_iter.next() {
                        if current_section == Section::Data {
                            let count = (*bytes).max(0) as usize;
                            data_address += count as u32;
                            data_bytes.resize(data_bytes.len() + count, 0x00);
                        }
                    }
                }
                ".align" => {
                    if let Some(Token::Immediate(n)) = tokens_iter.next() {
                        let align_bytes = 1u32 << (*n).clamp(0, 16);
                        let addr = match current_section {
                            Section::Text => text_address,
                            Section::Data => data_address,
                        };
                        let rem = addr % align_bytes;
                        if rem != 0 {
                            let pad = align_bytes - rem;
                            match current_section {
                                Section::Text => text_address += pad,
                                Section::Data => {
                                    data_address += pad;
                                    data_bytes.resize(data_bytes.len() + pad as usize, 0x00);
                                }
                            }
                        }
                    }
                }
                ".byte" => {
                    loop {
                        let mut lookahead = tokens_iter.clone();
                        if let Some(Token::Immediate(val)) = lookahead.next() {
                            tokens_iter.next();
                            if current_section == Section::Data {
                                data_address += 1;
                                data_bytes.push(*val as u8);
                            }
                            if let Some(Token::Comma) = tokens_iter.clone().next() {
                                tokens_iter.next();
                            } else {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
                ".half" | ".short" => {
                    loop {
                        let mut lookahead = tokens_iter.clone();
                        if let Some(Token::Immediate(val)) = lookahead.next() {
                            tokens_iter.next();
                            if current_section == Section::Data {
                                data_address += 2;
                                data_bytes.extend_from_slice(&(*val as u16).to_le_bytes());
                            }
                            if let Some(Token::Comma) = tokens_iter.clone().next() {
                                tokens_iter.next();
                            } else {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
                ".word" => {
                    loop {
                        let mut lookahead = tokens_iter.clone();
                        if let Some(Token::Immediate(val)) = lookahead.next() {
                            tokens_iter.next();
                            if current_section == Section::Data {
                                data_address += 4;
                                data_bytes.extend_from_slice(&(*val as u32).to_le_bytes());
                            }
                            if let Some(Token::Comma) = tokens_iter.clone().next() {
                                tokens_iter.next();
                            } else {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
                ".globl" | ".global" => {
                    tokens_iter.next();
                }
                _ => {}
            },
            Token::Instruction(inst) => {
                if current_section == Section::Text {
                    if inst == "la" {
                        text_address += 4;
                    } else if inst == "lb" || inst == "lh" || inst == "lw" || inst == "lbu" || inst == "lhu" {
                        let mut lookahead = tokens_iter.clone();
                        if let Some(Token::Register(_)) = lookahead.next() {
                            if let Some(Token::Comma) = lookahead.next() {
                                if let Some(Token::LabelRef(_)) = lookahead.next() {
                                    if !matches!(lookahead.next(), Some(Token::OpenParen)) {
                                        text_address += 4;
                                    }
                                }
                            }
                        }
                    } else if inst == "sb" || inst == "sh" || inst == "sw" {
                        let mut lookahead = tokens_iter.clone();
                        if let Some(Token::Register(_)) = lookahead.next() {
                            if let Some(Token::Comma) = lookahead.next() {
                                if let Some(Token::LabelRef(_)) = lookahead.next() {
                                    if let Some(Token::Comma) = lookahead.next() {
                                        text_address += 4;
                                    }
                                }
                            }
                        }
                    } else if inst == "li" {
                        let mut lookahead = tokens_iter.clone();
                        if let Some(Token::Register(_)) = lookahead.next() {
                            if let Some(Token::Comma) = lookahead.next() {
                                match lookahead.next() {
                                    Some(Token::Immediate(val)) => {
                                        if *val < -2048 || *val > 2047 {
                                            text_address += 4;
                                        }
                                    }
                                    Some(Token::LabelRef(_)) => {
                                        text_address += 4;
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    text_address += 4; // Adding 4 bytes to the PC
                }
            }
            Token::LabelDef(name) => {
                let addr = match current_section {
                    Section::Text => text_address,
                    Section::Data => data_address,
                };
                symbol_table.insert(name.clone(), addr);
            }
            _ => {} // Ignore the rest
        }
    }

    let mut machine_code = Vec::<InstructionCode>::new();
    let mut pc = 0;
    tokens_iter = tokens.iter();

    while let Some(token) = tokens_iter.next() {
        if let Token::Instruction(instruction) = token {
            match instruction.as_str() {
                // R-Type Instructions (ALU)
                // mnemonic rd, rs1, rs2
                "add" | "sub" | "sll" | "slt" | "sltu" | "xor" | "srl" | "sra" | "or" | "and" => {
                    let rd = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let rs1 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let rs2 = get_register_number(tokens_iter.next().unwrap());

                    // Map instruction to (funct3, funct7)
                    let (funct3, funct7) = match instruction.as_str() {
                        "add" => (0b000, 0b0000000),
                        "sub" => (0b000, 0b0100000),
                        "sll" => (0b001, 0b0000000),
                        "slt" => (0b010, 0b0000000),
                        "sltu" => (0b011, 0b0000000),
                        "xor" => (0b100, 0b0000000),
                        "srl" => (0b101, 0b0000000),
                        "sra" => (0b101, 0b0100000),
                        "or" => (0b110, 0b0000000),
                        "and" => (0b111, 0b0000000),
                        _ => unreachable!(),
                    };

                    let encoded = encode_r_type(0b0110011, rd, funct3, rs1, rs2, funct7);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("{} x{}, x{}, x{}", instruction, rd, rs1, rs2),
                        basic_dec: format!("{} x{}, x{}, x{}", instruction, rd, rs1, rs2),
                    });
                }

                // I-Type Instructions (ALU)
                // mnemonic rd, rs1, imm
                "addi" | "slti" | "sltiu" | "xori" | "ori" | "andi" | "slli" | "srli" | "srai" => {
                    let rd = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let rs1 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let imm = get_immediate_value(tokens_iter.next().unwrap());

                    // Shift instructions pack a specialized 'funct7' into the top bits of the immediate
                    let (funct3, actual_imm) = match instruction.as_str() {
                        "addi" => (0b000, imm),
                        "slti" => (0b010, imm),
                        "sltiu" => (0b011, imm),
                        "xori" => (0b100, imm),
                        "ori" => (0b110, imm),
                        "andi" => (0b111, imm),
                        "slli" => (0b001, imm & 0x1F),
                        "srli" => (0b101, imm & 0x1F),
                        // SRAI uses bit 30 to differentiate from SRLI
                        "srai" => (0b101, (imm & 0x1F) | 0b010000000000),
                        _ => unreachable!(),
                    };

                    let encoded = encode_i_type(0b0010011, rd, funct3, rs1, actual_imm);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("{} x{}, x{}, {}", instruction, rd, rs1, imm),
                        basic_dec: format!("{} x{}, x{}, {}", instruction, rd, rs1, imm),
                    });
                }

                // I-Type Instructions (Loads & JALR)
                "lb" | "lh" | "lw" | "lbu" | "lhu" | "jalr" => {
                    let rd = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma

                    let next_token = tokens_iter.next().unwrap();
                    match next_token {
                        Token::LabelRef(label_name) => {
                            let mut lookahead = tokens_iter.clone();
                            if let Some(Token::OpenParen) = lookahead.next() {
                                // Variant: lw rd, label(rs1)
                                tokens_iter.next(); // Skip OpenParen
                                let rs1 = get_register_number(tokens_iter.next().unwrap());
                                tokens_iter.next(); // Skip CloseParen
                                let imm = *symbol_table
                                    .get(label_name)
                                    .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                                let funct3 = match instruction.as_str() {
                                    "lb" => 0b000,
                                    "lh" => 0b001,
                                    "lw" => 0b010,
                                    "lbu" => 0b100,
                                    "lhu" => 0b101,
                                    "jalr" => 0b000,
                                    _ => unreachable!(),
                                };
                                let opcode = if instruction == "jalr" { 0b1100111 } else { 0b0000011 };
                                let encoded = encode_i_type(opcode, rd, funct3, rs1, imm);
                                machine_code.push(InstructionCode {
                                    breakpoint: false,
                                    address: pc,
                                    instruction: encoded,
                                    basic_hex: format!("{} x{}, {}(x{})", instruction, rd, imm, rs1),
                                    basic_dec: format!("{} x{}, {}(x{})", instruction, rd, imm, rs1),
                                });
                            } else {
                                // Pseudo-instruction: lw rd, label
                                // Expands to: lui rd, hi ; lw rd, lo(rd)
                                let target_addr = *symbol_table
                                    .get(label_name)
                                    .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                                let lo = (target_addr as i32) & 0xFFF;
                                let hi = ((target_addr as i32 + 0x800) as u32) >> 12;

                                let inst_lui = encode_u_type(0b0110111, rd, hi);
                                machine_code.push(InstructionCode {
                                    breakpoint: false,
                                    address: pc,
                                    instruction: inst_lui,
                                    basic_hex: format!("lui x{}, {:#x}", rd, hi),
                                    basic_dec: format!("lui x{}, {}", rd, hi),
                                });
                                pc += 4;

                                let funct3 = match instruction.as_str() {
                                    "lb" => 0b000,
                                    "lh" => 0b001,
                                    "lw" => 0b010,
                                    "lbu" => 0b100,
                                    "lhu" => 0b101,
                                    _ => unreachable!(),
                                };
                                let inst_load = encode_i_type(0b0000011, rd, funct3, rd, lo as u32);
                                machine_code.push(InstructionCode {
                                    breakpoint: false,
                                    address: pc,
                                    instruction: inst_load,
                                    basic_hex: format!("{} x{}, {:#x}(x{})", instruction, rd, lo, rd),
                                    basic_dec: format!("{} x{}, {}(x{})", instruction, rd, lo, rd),
                                });
                            }
                        }
                        Token::OpenParen => {
                            // Variant: lw rd, (rs1) -> imm = 0
                            let rs1 = get_register_number(tokens_iter.next().unwrap());
                            tokens_iter.next(); // Skip CloseParen
                            let funct3 = match instruction.as_str() {
                                "lb" => 0b000,
                                "lh" => 0b001,
                                "lw" => 0b010,
                                "lbu" => 0b100,
                                "lhu" => 0b101,
                                "jalr" => 0b000,
                                _ => unreachable!(),
                            };
                            let opcode = if instruction == "jalr" { 0b1100111 } else { 0b0000011 };
                            let encoded = encode_i_type(opcode, rd, funct3, rs1, 0);
                            machine_code.push(InstructionCode {
                                breakpoint: false,
                                address: pc,
                                instruction: encoded,
                                basic_hex: format!("{} x{}, 0(x{})", instruction, rd, rs1),
                                basic_dec: format!("{} x{}, 0(x{})", instruction, rd, rs1),
                            });
                        }
                        Token::Immediate(val) => {
                            // Standard variant: lw rd, imm(rs1)
                            tokens_iter.next(); // Skip OpenParen
                            let rs1 = get_register_number(tokens_iter.next().unwrap());
                            tokens_iter.next(); // Skip CloseParen
                            let imm = *val as u32;
                            let funct3 = match instruction.as_str() {
                                "lb" => 0b000,
                                "lh" => 0b001,
                                "lw" => 0b010,
                                "lbu" => 0b100,
                                "lhu" => 0b101,
                                "jalr" => 0b000,
                                _ => unreachable!(),
                            };
                            let opcode = if instruction == "jalr" { 0b1100111 } else { 0b0000011 };
                            let encoded = encode_i_type(opcode, rd, funct3, rs1, imm);
                            machine_code.push(InstructionCode {
                                breakpoint: false,
                                address: pc,
                                instruction: encoded,
                                basic_hex: format!("{} x{}, {}(x{})", instruction, rd, val, rs1),
                                basic_dec: format!("{} x{}, {}(x{})", instruction, rd, val, rs1),
                            });
                        }
                        _ => panic!("Unexpected token in load instruction: {:?}", next_token),
                    }
                }

                // S-Type Instructions
                "sb" | "sh" | "sw" => {
                    let rs2 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma

                    let next_token = tokens_iter.next().unwrap();
                    match next_token {
                        Token::LabelRef(label_name) => {
                            let mut lookahead = tokens_iter.clone();
                            if let Some(Token::OpenParen) = lookahead.next() {
                                // Variant: sw rs2, label(rs1)
                                tokens_iter.next(); // Skip OpenParen
                                let rs1 = get_register_number(tokens_iter.next().unwrap());
                                tokens_iter.next(); // Skip CloseParen
                                let imm = *symbol_table
                                    .get(label_name)
                                    .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                                let funct3 = match instruction.as_str() {
                                    "sb" => 0b000,
                                    "sh" => 0b001,
                                    "sw" => 0b010,
                                    _ => unreachable!(),
                                };
                                let encoded = encode_s_type(0b0100011, funct3, rs1, rs2, imm);
                                machine_code.push(InstructionCode {
                                    breakpoint: false,
                                    address: pc,
                                    instruction: encoded,
                                    basic_hex: format!("{} x{}, {}(x{})", instruction, rs2, imm, rs1),
                                    basic_dec: format!("{} x{}, {}(x{})", instruction, rs2, imm, rs1),
                                });
                            } else if let Some(Token::Comma) = lookahead.next() {
                                // Pseudo-instruction: sw rs2, label, rt
                                tokens_iter.next(); // Skip comma
                                let rt = get_register_number(tokens_iter.next().unwrap());
                                let target_addr = *symbol_table
                                    .get(label_name)
                                    .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                                let lo = (target_addr as i32) & 0xFFF;
                                let hi = ((target_addr as i32 + 0x800) as u32) >> 12;

                                let inst_lui = encode_u_type(0b0110111, rt, hi);
                                machine_code.push(InstructionCode {
                                    breakpoint: false,
                                    address: pc,
                                    instruction: inst_lui,
                                    basic_hex: format!("lui x{}, {:#x}", rt, hi),
                                    basic_dec: format!("lui x{}, {}", rt, hi),
                                });
                                pc += 4;

                                let funct3 = match instruction.as_str() {
                                    "sb" => 0b000,
                                    "sh" => 0b001,
                                    "sw" => 0b010,
                                    _ => unreachable!(),
                                };
                                let inst_store = encode_s_type(0b0100011, funct3, rt, rs2, lo as u32);
                                machine_code.push(InstructionCode {
                                    breakpoint: false,
                                    address: pc,
                                    instruction: inst_store,
                                    basic_hex: format!("{} x{}, {:#x}(x{})", instruction, rs2, lo, rt),
                                    basic_dec: format!("{} x{}, {}(x{})", instruction, rs2, lo, rt),
                                });
                            } else {
                                panic!("Invalid syntax for store instruction to label");
                            }
                        }
                        Token::OpenParen => {
                            // Variant: sw rs2, (rs1) -> imm = 0
                            let rs1 = get_register_number(tokens_iter.next().unwrap());
                            tokens_iter.next(); // Skip CloseParen
                            let funct3 = match instruction.as_str() {
                                "sb" => 0b000,
                                "sh" => 0b001,
                                "sw" => 0b010,
                                _ => unreachable!(),
                            };
                            let encoded = encode_s_type(0b0100011, funct3, rs1, rs2, 0);
                            machine_code.push(InstructionCode {
                                breakpoint: false,
                                address: pc,
                                instruction: encoded,
                                basic_hex: format!("{} x{}, 0(x{})", instruction, rs2, rs1),
                                basic_dec: format!("{} x{}, 0(x{})", instruction, rs2, rs1),
                            });
                        }
                        Token::Immediate(val) => {
                            // Standard variant: sw rs2, imm(rs1)
                            tokens_iter.next(); // Skip OpenParen
                            let rs1 = get_register_number(tokens_iter.next().unwrap());
                            tokens_iter.next(); // Skip CloseParen
                            let imm = *val as u32;
                            let funct3 = match instruction.as_str() {
                                "sb" => 0b000,
                                "sh" => 0b001,
                                "sw" => 0b010,
                                _ => unreachable!(),
                            };
                            let encoded = encode_s_type(0b0100011, funct3, rs1, rs2, imm);
                            machine_code.push(InstructionCode {
                                breakpoint: false,
                                address: pc,
                                instruction: encoded,
                                basic_hex: format!("{} x{}, {}(x{})", instruction, rs2, val, rs1),
                                basic_dec: format!("{} x{}, {}(x{})", instruction, rs2, val, rs1),
                            });
                        }
                        _ => panic!("Unexpected token in store instruction: {:?}", next_token),
                    }
                }

                // B-Type Instructions (Branches)
                // mnemonic rs1, rs2, label
                "beq" | "bne" | "blt" | "bge" | "bltu" | "bgeu" => {
                    let rs1 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let rs2 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma

                    let label_token = tokens_iter.next().unwrap();
                    let offset = if let Token::LabelRef(label_name) = label_token {
                        let target_addr = symbol_table
                            .get(label_name)
                            .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                        (*target_addr as i32 - pc as i32) as u32
                    } else {
                        panic!("Expected a label reference for branch!");
                    };

                    let funct3 = match instruction.as_str() {
                        "beq" => 0b000,
                        "bne" => 0b001,
                        "blt" => 0b100,
                        "bge" => 0b101,
                        "bltu" => 0b110,
                        "bgeu" => 0b111,
                        _ => unreachable!(),
                    };

                    let encoded = encode_b_type(0b1100011, funct3, rs1, rs2, offset);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("{} x{}, x{}, {:#x}", instruction, rs1, rs2, offset),
                        basic_dec: format!("{} x{}, x{}, {}", instruction, rs1, rs2, offset),
                    });
                }

                // U-Type Instructions
                // mnemonic rd, imm
                "lui" | "auipc" => {
                    let rd = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let imm = get_immediate_value(tokens_iter.next().unwrap());

                    let opcode = match instruction.as_str() {
                        "lui" => 0b0110111,
                        "auipc" => 0b0010111,
                        _ => unreachable!(),
                    };

                    let encoded = encode_u_type(opcode, rd, imm);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("{} x{}, {}", instruction, rd, imm),
                        basic_dec: format!("{} x{}, {}", instruction, rd, imm),
                    });
                }

                // J-Type Instructions
                // mnemonic rd, label  OR  mnemonic label (default rd = ra / x1)
                "jal" => {
                    let first_token = tokens_iter.next().unwrap();
                    let (rd, label_token) = match first_token {
                        Token::Register(_) => {
                            let rd = get_register_number(first_token);
                            tokens_iter.next(); // Skip comma
                            let label_token = tokens_iter.next().unwrap();
                            (rd, label_token)
                        }
                        Token::LabelRef(_) => (1, first_token),
                        _ => panic!("Expected register or label reference for jal"),
                    };

                    let offset = if let Token::LabelRef(label_name) = label_token {
                        let target_addr = symbol_table
                            .get(label_name)
                            .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                        (*target_addr as i32 - pc as i32) as u32
                    } else {
                        panic!("Expected a label reference for jal!");
                    };

                    let encoded = encode_j_type(0b1101111, rd, offset);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("{} x{}, {:#x}", instruction, rd, offset),
                        basic_dec: format!("{} x{}, {}", instruction, rd, offset),
                    });
                }

                // System / Environment Instructions
                "ecall" | "ebreak" => {
                    let encoded = match instruction.as_str() {
                        "ecall" => 0x00000073,  // Translates to 000000000000 00000 000 00000 1110011
                        "ebreak" => 0x00100073, // Translates to 000000000001 00000 000 00000 1110011
                        _ => unreachable!(),
                    };
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("{}", instruction),
                        basic_dec: format!("{}", instruction),
                    });
                }

                // RV32M Extension (Multiply/Divide)
                "mul" | "mulh" | "mulhsu" | "mulhu" | "div" | "divu" | "rem" | "remu" => {
                    let rd = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let rs1 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let rs2 = get_register_number(tokens_iter.next().unwrap());

                    let funct3 = match instruction.as_str() {
                        "mul" => 0b000,
                        "mulh" => 0b001,
                        "mulhsu" => 0b010,
                        "mulhu" => 0b011,
                        "div" => 0b100,
                        "divu" => 0b101,
                        "rem" => 0b110,
                        "remu" => 0b111,
                        _ => unreachable!(),
                    };

                    // RV32M instructions all share opcode 0x33 (0b0110011) and funct7 0x01 (0b0000001)
                    let encoded = encode_r_type(0b0110011, rd, funct3, rs1, rs2, 0b0000001);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("{} x{}, x{}, x{}", instruction, rd, rs1, rs2),
                        basic_dec: format!("{} x{}, x{}, x{}", instruction, rd, rs1, rs2),
                    });
                }

                // Pseudo-Instructions
                "nop" => {
                    // nop is equivalent to: addi x0, x0, 0
                    let encoded = encode_i_type(0b0010011, 0, 0b000, 0, 0);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("addi x0, x0, 0"),
                        basic_dec: format!("addi x0, x0, 0"),
                    });
                }

                "mv" => {
                    // mv rd, rs is equivalent to: addi rd, rs, 0
                    let rd = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let rs = get_register_number(tokens_iter.next().unwrap());

                    let encoded = encode_i_type(0b0010011, rd, 0b000, rs, 0);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("addi x{}, x{}, 0", rd, rs),
                        basic_dec: format!("addi x{}, x{}, 0", rd, rs),
                    });
                }

                "ret" => {
                    // ret is equivalent to: jalr x0, 0(x1)  (Jump to Return Address)
                    let encoded = encode_i_type(0b1100111, 0, 0b000, 1, 0);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("jalr x0, 0(x1)"),
                        basic_dec: format!("jalr x0, 0(x1)"),
                    });
                }

                "jr" => {
                    // jr rs is equivalent to: jalr x0, 0(rs)
                    let rs = get_register_number(tokens_iter.next().unwrap());

                    let encoded = encode_i_type(0b1100111, 0, 0b000, rs, 0);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("jalr x0, 0(x{})", rs),
                        basic_dec: format!("jalr x0, 0(x{})", rs),
                    });
                }

                "ble" => {
                    // ble rs1, rs2, label is equivalent to: bge rs2, rs1, label
                    let rs1 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let rs2 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma

                    let label_token = tokens_iter.next().unwrap();
                    let offset = if let Token::LabelRef(label_name) = label_token {
                        let target_addr = symbol_table
                            .get(label_name)
                            .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                        (*target_addr as i32 - pc as i32) as u32
                    } else {
                        panic!("Expected a label reference for ble!");
                    };

                    let encoded = encode_b_type(0b1100011, 0b101, rs2, rs1, offset);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("bge x{}, x{}, {:#x}", rs2, rs1, offset),
                        basic_dec: format!("bge x{}, x{}, {}", rs2, rs1, offset),
                    });
                }

                "bgt" => {
                    // bgt rs1, rs2, label is equivalent to: blt rs2, rs1, label
                    let rs1 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let rs2 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma

                    let label_token = tokens_iter.next().unwrap();
                    let offset = if let Token::LabelRef(label_name) = label_token {
                        let target_addr = symbol_table
                            .get(label_name)
                            .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                        (*target_addr as i32 - pc as i32) as u32
                    } else {
                        panic!("Expected a label reference for bgt!");
                    };

                    let encoded = encode_b_type(0b1100011, 0b100, rs2, rs1, offset);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("blt x{}, x{}, {:#x}", rs2, rs1, offset),
                        basic_dec: format!("blt x{}, x{}, {}", rs2, rs1, offset),
                    });
                }

                "bgtu" => {
                    // bgtu rs1, rs2, label is equivalent to: bltu rs2, rs1, label
                    let rs1 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let rs2 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma

                    let label_token = tokens_iter.next().unwrap();
                    let offset = if let Token::LabelRef(label_name) = label_token {
                        let target_addr = symbol_table
                            .get(label_name)
                            .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                        (*target_addr as i32 - pc as i32) as u32
                    } else {
                        panic!("Expected a label reference for bgtu!");
                    };

                    let encoded = encode_b_type(0b1100011, 0b110, rs2, rs1, offset);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("bltu x{}, x{}, {:#x}", rs2, rs1, offset),
                        basic_dec: format!("bltu x{}, x{}, {}", rs2, rs1, offset),
                    });
                }

                "bnez" => {
                    // bnez rs, label is equivalent to: bne rs, x0, label
                    let rs = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma

                    let label_token = tokens_iter.next().unwrap();
                    let offset = if let Token::LabelRef(label_name) = label_token {
                        let target_addr = symbol_table
                            .get(label_name)
                            .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                        (*target_addr as i32 - pc as i32) as u32
                    } else {
                        panic!("Expected a label reference for bnez!");
                    };

                    let encoded = encode_b_type(0b1100011, 0b001, rs, 0, offset);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("bne x{}, x0, {:#x}", rs, offset),
                        basic_dec: format!("bne x{}, x0, {}", rs, offset),
                    });
                }

                "beqz" => {
                    // beqz rs, label is equivalent to: beq rs, x0, label
                    let rs = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma

                    let label_token = tokens_iter.next().unwrap();
                    let offset = if let Token::LabelRef(label_name) = label_token {
                        let target_addr = symbol_table
                            .get(label_name)
                            .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                        (*target_addr as i32 - pc as i32) as u32
                    } else {
                        panic!("Expected a label reference for beqz!");
                    };

                    let encoded = encode_b_type(0b1100011, 0b000, rs, 0, offset);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("beq x{}, x0, {:#x}", rs, offset),
                        basic_dec: format!("beq x{}, x0, {}", rs, offset),
                    });
                }

                "j" => {
                    // j label is equivalent to: jal x0, label
                    let label_token = tokens_iter.next().unwrap();
                    let offset = if let Token::LabelRef(label_name) = label_token {
                        let target_addr = symbol_table
                            .get(label_name)
                            .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                        (*target_addr as i32 - pc as i32) as u32
                    } else {
                        panic!("Expected a label reference for j!");
                    };

                    let encoded = encode_j_type(0b1101111, 0, offset);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: encoded,
                        basic_hex: format!("jal x0, {:#x}", offset),
                        basic_dec: format!("jal x0, {}", offset),
                    });
                }

                "li" => {
                    let rd = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let imm_token = tokens_iter.next().unwrap();
                    let imm = match imm_token {
                        Token::Immediate(val) => *val,
                        Token::LabelRef(label_name) => {
                            let target_addr = symbol_table
                                .get(label_name)
                                .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                            *target_addr as i32
                        }
                        _ => panic!("Expected immediate or label reference for li"),
                    };

                    if imm >= -2048 && imm <= 2047 {
                        let encoded = encode_i_type(0b0010011, rd, 0b000, 0, imm as u32);
                        machine_code.push(InstructionCode {
                            breakpoint: false,
                            address: pc,
                            instruction: encoded,
                            basic_hex: format!("addi x{}, x0, {}", rd, imm),
                            basic_dec: format!("addi x{}, x0, {}", rd, imm),
                        });
                    } else {
                        let lo = (imm << 20) >> 20;
                        let hi = ((imm as u32).wrapping_sub(lo as u32)) >> 12;

                        let inst_lui = encode_u_type(0b0110111, rd, hi);
                        machine_code.push(InstructionCode {
                            breakpoint: false,
                            address: pc,
                            instruction: inst_lui,
                            basic_hex: format!("lui x{}, {:#x}", rd, hi),
                            basic_dec: format!("lui x{}, {}", rd, hi),
                        });
                        pc += 4;

                        let inst_addi = encode_i_type(0b0010011, rd, 0b000, rd, lo as u32);
                        machine_code.push(InstructionCode {
                            breakpoint: false,
                            address: pc,
                            instruction: inst_addi,
                            basic_hex: format!("addi x{}, x{}, {:#x}", rd, rd, lo),
                            basic_dec: format!("addi x{}, x{}, {}", rd, rd, lo),
                        });
                    }
                }

                "la" => {
                    let rd = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next();
                    let label_token = tokens_iter.next().unwrap();
                    let offset = if let Token::LabelRef(label_name) = label_token {
                        let target_addr = symbol_table
                            .get(label_name)
                            .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                        *target_addr
                    } else {
                        panic!("Expected a label reference for la!");
                    };

                    let lo = (offset as i32) & 0xFFF;
                    let hi = ((offset as i32 + 0x800) as u32) >> 12;

                    let inst_lui = encode_u_type(0b0110111, rd, hi);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: inst_lui,
                        basic_hex: format!("lui x{}, {:#x}", rd, hi),
                        basic_dec: format!("lui x{}, {}", rd, hi),
                    });
                    pc += 4;

                    let inst_addi = encode_i_type(0b0010011, rd, 0b000, rd, lo as u32);
                    machine_code.push(InstructionCode {
                        breakpoint: false,
                        address: pc,
                        instruction: inst_addi,
                        basic_hex: format!("addi x{}, x{}, {:#x}", rd, rd, lo),
                        basic_dec: format!("addi x{}, x{}, {}", rd, rd, lo),
                    });
                }

                _ => panic!("Unsupported instruction: {}", instruction),
            }
            pc += 4;
        }
    }

    Ok(AssembledProgram {
        code: machine_code,
        data: data_bytes,
    })
}
