use crate::lexer::Token;

// Layout: [ funct7 (7) ] [ rs2 (5) ] [ rs1 (5) ] [ funct3 (3) ] [ rd (5) ] [ opcode (7) ]
pub fn encode_r_type(opcode: u32, rd: u32, funct3: u32, rs1: u32, rs2: u32, funct7: u32) -> u32 {
    let mut inst = 0;
    inst |= opcode & 0x7F;
    inst |= (rd & 0x1F) << 7;
    inst |= (funct3 & 0x7) << 12;
    inst |= (rs1 & 0x1F) << 15;
    inst |= (rs2 & 0x1F) << 20;
    inst |= (funct7 & 0x7F) << 25;
    inst
}

// Layout: [ imm (12) ] [ rs1 (5) ] [ funct3 (3) ] [ rd (5) ] [ opcode (7) ]
pub fn encode_i_type(opcode: u32, rd: u32, funct3: u32, rs1: u32, imm: u32) -> u32 {
    let mut inst = 0;

    inst |= opcode & 0x7F; // Add 7 final bits
    inst |= (rd & 0x1F) << 7; // Add 5 final bits shifted to the left by 7
    inst |= (funct3 & 0x7) << 12; // Add 3 final bits shifted to the left by 12
    inst |= (rs1 & 0x1F) << 15; // Add 5 final bits shifted to the left by 15
    inst |= (imm & 0xFFF) << 20; // Add 12 final bits shifted to the left by 20

    inst
}

/// Layout: [ imm[11:5] (7) ] [ rs2 (5) ] [ rs1 (5) ] [ funct3 (3) ] [ imm[4:0] (5) ] [ opcode (7) ]
pub fn encode_s_type(opcode: u32, funct3: u32, rs1: u32, rs2: u32, imm: u32) -> u32 {
    let mut inst = 0;
    inst |= opcode & 0x7F;
    inst |= (imm & 0x1F) << 7;          // imm[4:0]
    inst |= (funct3 & 0x7) << 12;
    inst |= (rs1 & 0x1F) << 15;
    inst |= (rs2 & 0x1F) << 20;
    inst |= ((imm >> 5) & 0x7F) << 25;  // imm[11:5]
    inst
}

/// Layout: [ imm[12] ] [ imm[10:5] ] [ rs2 (5) ] [ rs1 (5) ] [ funct3 (3) ] [ imm[4:1] ] [ imm[11] ] [ opcode (7) ]
pub fn encode_b_type(opcode: u32, funct3: u32, rs1: u32, rs2: u32, imm: u32) -> u32 {
    let mut inst = 0;
    inst |= opcode & 0x7F;
    inst |= ((imm >> 11) & 0x1) << 7;   // imm[11]
    inst |= ((imm >> 1) & 0xF) << 8;    // imm[4:1]
    inst |= (funct3 & 0x7) << 12;
    inst |= (rs1 & 0x1F) << 15;
    inst |= (rs2 & 0x1F) << 20;
    inst |= ((imm >> 5) & 0x3F) << 25;  // imm[10:5]
    inst |= ((imm >> 12) & 0x1) << 31;  // imm[12]
    inst
}

pub fn encode_u_type(opcode: u32, rd: u32, imm: u32) -> u32 {
    let mut inst = 0;
    inst |= opcode & 0x7F;
    inst |= (rd & 0x1F) << 7;
    // The immediate in U-type occupies the upper 20 bits (bits 12 to 31)
    inst |= (imm & 0xFFFFF) << 12; 
    inst
}


/// Layout: [ imm[20] ] [ imm[10:1] ] [ imm[11] ] [ imm[19:12] ] [ rd (5) ] [ opcode (7) ]
pub fn encode_j_type(opcode: u32, rd: u32, imm: u32) -> u32 {
    let mut inst = 0;
    inst |= opcode & 0x7F;
    inst |= (rd & 0x1F) << 7;
    inst |= ((imm >> 12) & 0xFF) << 12; // imm[19:12]
    inst |= ((imm >> 11) & 0x1) << 20;  // imm[11]
    inst |= ((imm >> 1) & 0x3FF) << 21; // imm[10:1]
    inst |= ((imm >> 20) & 0x1) << 31;  // imm[20]
    inst
}

pub fn get_register_number(token: &Token) -> u32 {
    match token {
        Token::Register(name) => {
            // Check if it's an ABI name or a standard x0-x31 name
            match name.as_str() {
                "zero" | "x0" => 0,
                "ra" | "x1" => 1,
                "sp" | "x2" => 2,
                "gp" | "x3" => 3,
                "tp" | "x4" => 4,
                "t0" | "x5" => 5,
                "t1" | "x6" => 6,
                "t2" | "x7" => 7,
                "s0" | "fp" | "x8" => 8,
                "s1" | "x9" => 9,
                "a0" | "x10" => 10,
                "a1" | "x11" => 11,
                "a2" | "x12" => 12,
                "a3" | "x13" => 13,
                "a4" | "x14" => 14,
                "a5" | "x15" => 15,
                "a6" | "x16" => 16,
                "a7" | "x17" => 17,
                "s2" | "x18" => 18,
                "s3" | "x19" => 19,
                "s4" | "x20" => 20,
                "s5" | "x21" => 21,
                "s6" | "x22" => 22,
                "s7" | "x23" => 23,
                "s8" | "x24" => 24,
                "s9" | "x25" => 25,
                "s10" | "x26" => 26,
                "s11" | "x27" => 27,
                "t3" | "x28" => 28,
                "t4" | "x29" => 29,
                "t5" | "x30" => 30,
                "t6" | "x31" => 31,
                _ => {
                    panic!("Unknown register alias: {}", name);
                }
            }
        }
        _ => panic!("Expected Register token!"),
    }
}

pub fn get_immediate_value(token: &Token) -> u32 {
    if let Token::Immediate(val) = token {
        *val as u32 // Cast the i32 to u32 so it plays nicely with bitwise logic
    } else {
        panic!("Expected Immediate token!");
    }
}