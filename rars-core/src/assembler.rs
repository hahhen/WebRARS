use crate::encoders::{
    encode_b_type, encode_i_type, encode_j_type, encode_r_type, encode_s_type, encode_u_type,
    get_immediate_value, get_register_number,
};
use crate::lexer::{Lexer, Token};
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct AssembledProgram {
    code: Vec<u32>,
    data: Vec<u8>,
}

#[wasm_bindgen]
impl AssembledProgram {
    // JavaScript can access program.code and program.data!
    #[wasm_bindgen(getter)]
    pub fn code(&self) -> Vec<u32> {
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
                _ => {}
            },
            Token::Instruction(inst) => {
                if current_section == Section::Text {
                    if inst == "la" {
                        text_address += 4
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

    let mut machine_code = Vec::new();
    let mut pc = 0;
    tokens_iter = tokens.iter();

    while let Some(token) = tokens_iter.next() {
        if let Token::Instruction(instruction) = token {
            match instruction.as_str() {
                // R-Type Instructions (ALU)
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
                    machine_code.push(encoded);
                }

                // I-Type Instructions (ALU)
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
                    machine_code.push(encoded);
                }

                // I-Type Instructions (Loads & JALR)
                // Using imm(rs1) syntax
                "lb" | "lh" | "lw" | "lbu" | "lhu" | "jalr" => {
                    let rd = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let imm = get_immediate_value(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip OpenParen '('
                    let rs1 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip CloseParen ')'

                    if instruction == "jalr" {
                        let encoded = encode_i_type(0b1100111, rd, 0b000, rs1, imm);
                        machine_code.push(encoded);
                    } else {
                        let funct3 = match instruction.as_str() {
                            "lb" => 0b000,
                            "lh" => 0b001,
                            "lw" => 0b010,
                            "lbu" => 0b100,
                            "lhu" => 0b101,
                            _ => unreachable!(),
                        };
                        let encoded = encode_i_type(0b0000011, rd, funct3, rs1, imm);
                        machine_code.push(encoded);
                    }
                }

                // S-Type Instructions
                "sb" | "sh" | "sw" => {
                    let rs2 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let imm = get_immediate_value(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip OpenParen '('
                    let rs1 = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip CloseParen ')'

                    let funct3 = match instruction.as_str() {
                        "sb" => 0b000,
                        "sh" => 0b001,
                        "sw" => 0b010,
                        _ => unreachable!(),
                    };
                    let encoded = encode_s_type(0b0100011, funct3, rs1, rs2, imm);
                    machine_code.push(encoded);
                }

                // B-Type Instructions (Branches)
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
                    machine_code.push(encoded);
                }

                // U-Type Instructions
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
                    machine_code.push(encoded);
                }

                // J-Type Instructions
                "jal" => {
                    let rd = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma

                    let label_token = tokens_iter.next().unwrap();
                    let offset = if let Token::LabelRef(label_name) = label_token {
                        let target_addr = symbol_table
                            .get(label_name)
                            .unwrap_or_else(|| panic!("Undefined label: {}", label_name));
                        (*target_addr as i32 - pc as i32) as u32
                    } else {
                        panic!("Expected a label reference for jal!");
                    };

                    let encoded = encode_j_type(0b1101111, rd, offset);
                    machine_code.push(encoded);
                }

                // System / Environment Instructions
                "ecall" | "ebreak" => {
                    let encoded = match instruction.as_str() {
                        "ecall" => 0x00000073,  // Translates to 000000000000 00000 000 00000 1110011
                        "ebreak" => 0x00100073, // Translates to 000000000001 00000 000 00000 1110011
                        _ => unreachable!(),
                    };
                    machine_code.push(encoded);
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
                    machine_code.push(encoded);
                }

                // Pseudo-Instructions
                "nop" => {
                    // nop is equivalent to: addi x0, x0, 0
                    let encoded = encode_i_type(0b0010011, 0, 0b000, 0, 0);
                    machine_code.push(encoded);
                }

                "mv" => {
                    // mv rd, rs is equivalent to: addi rd, rs, 0
                    let rd = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let rs = get_register_number(tokens_iter.next().unwrap());

                    let encoded = encode_i_type(0b0010011, rd, 0b000, rs, 0);
                    machine_code.push(encoded);
                }

                "ret" => {
                    // ret is equivalent to: jalr x0, 0(x1)  (Jump to Return Address)
                    let encoded = encode_i_type(0b1100111, 0, 0b000, 1, 0);
                    machine_code.push(encoded);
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
                    machine_code.push(encoded);
                }

                "li" => {
                    // li rd, imm is equivalent to: addi rd, x0, imm
                    let rd = get_register_number(tokens_iter.next().unwrap());
                    tokens_iter.next(); // Skip comma
                    let imm = get_immediate_value(tokens_iter.next().unwrap());

                    let encoded = encode_i_type(0b0010011, rd, 0b000, 0, imm);
                    machine_code.push(encoded);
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
                    machine_code.push(inst_lui);
                    pc += 4;

                    let inst_addi = encode_i_type(0b0010011, rd, 0b000, rd, lo as u32);
                    machine_code.push(inst_addi);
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
