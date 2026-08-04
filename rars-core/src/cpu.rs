use crate::assembler::AssembledProgram;
use wasm_bindgen::prelude::*;

// Exposing the CPU to JS
#[wasm_bindgen]
pub struct RiscvCpu {
    registers: [u32; 32],
    pc: u32,
    memory: Vec<u8>,
    pub input_mode: InputMode,
    pub is_halted: bool,
    pub heap_pointer: usize,
    pub program_size: usize,
    stdout: String,
}

#[wasm_bindgen]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum InputMode {
    None,
    Integer,
    Character,
    String,
}

#[wasm_bindgen]
impl RiscvCpu {
    // Constructor for JS
    #[wasm_bindgen(constructor)]
    pub fn new() -> RiscvCpu {
        let mut cpu = RiscvCpu {
            registers: [0; 32],
            pc: 0,
            memory: vec![0; 1024 * 1024], // 1MB Memory (0x100000)
            input_mode: InputMode::None,
            is_halted: false,
            heap_pointer: 0x20000,
            program_size: 0,
            stdout: String::new(),
        };
        // Initialize sp (x2) to top of memory
        cpu.registers[2] = cpu.memory.len() as u32; // 0x00100000
        cpu
    }

    pub fn step(&mut self) -> u32 {
        if self.is_halted {
            self.stdout
                .push_str("\n-- program is finished running (0) --\n");
            return 0;
        }

        let pc: usize = self.pc as usize;
        if (self.program_size > 0 && pc >= self.program_size) || pc + 4 > self.memory.len() {
            self.is_halted = true;
            self.stdout
                .push_str("\n-- program is finished running (0) --\n");
            return 0;
        }

        let instruction_bytes: [u8; 4] = self.memory[pc..pc + 4].try_into().unwrap();
        let instruction: u32 = u32::from_le_bytes(instruction_bytes);

        // Decode
        // Always in the same position
        let opcode: u32 = instruction & 0x7F;
        let rd: usize = ((instruction >> 7) & 0x1F) as usize;
        let funct3: u32 = (instruction >> 12) & 0x7;
        let rs1: usize = ((instruction >> 15) & 0x1F) as usize;
        let rs2: usize = ((instruction >> 20) & 0x1F) as usize;
        let funct7: u32 = (instruction >> 25) & 0x7F;

        let mut next_pc = self.pc.wrapping_add(4);
        match opcode {
            // U-Type: LUI (Load Upper Immediate)
            0x37 => {
                if rd != 0 {
                    self.registers[rd] = instruction & 0xFFFFF000;
                }
            }

            // U-Type: AUIPC (Add Upper Immediate to PC)
            0x17 => {
                if rd != 0 {
                    self.registers[rd] = self.pc.wrapping_add(instruction & 0xFFFFF000);
                }
            }

            // J-Type: JAL (Jump and Link)
            0x6F => {
                let imm20 = (instruction >> 31) & 0x1;
                let imm10_1 = (instruction >> 21) & 0x3FF;
                let imm11 = (instruction >> 20) & 0x1;
                let imm19_12 = (instruction >> 12) & 0xFF;

                let imm = (imm20 << 20) | (imm19_12 << 12) | (imm11 << 11) | (imm10_1 << 1);
                let imm_sign_ext = ((imm as i32) << 11) >> 11;

                if rd != 0 {
                    self.registers[rd] = next_pc;
                }
                next_pc = self.pc.wrapping_add(imm_sign_ext as u32);
            }

            // I-Type: JALR (Jump and Link Register)
            0x67 => {
                let imm = ((instruction as i32) >> 20) as u32;
                let target = self.registers[rs1].wrapping_add(imm) & !1;

                if rd != 0 {
                    self.registers[rd] = next_pc;
                }
                next_pc = target;
            }

            // B-Type: Branches
            0x63 => {
                let imm12 = (instruction >> 31) & 0x1;
                let imm10_5 = (instruction >> 25) & 0x3F;
                let imm4_1 = (instruction >> 8) & 0xF;
                let imm11 = (instruction >> 7) & 0x1;

                let imm = (imm12 << 12) | (imm11 << 11) | (imm10_5 << 5) | (imm4_1 << 1);
                let imm_sign_ext = ((imm as i32) << 19) >> 19;

                let val1 = self.registers[rs1];
                let val2 = self.registers[rs2];

                let take_branch = match funct3 {
                    0x0 => val1 == val2,                   // BEQ
                    0x1 => val1 != val2,                   // BNE
                    0x4 => (val1 as i32) < (val2 as i32),  // BLT
                    0x5 => (val1 as i32) >= (val2 as i32), // BGE
                    0x6 => val1 < val2,                    // BLTU
                    0x7 => val1 >= val2,                   // BGEU
                    _ => panic!("Unknown Branch funct3: 0x{:X}", funct3),
                };

                if take_branch {
                    next_pc = self.pc.wrapping_add(imm_sign_ext as u32);
                }
            }

            // I-Type: Loads
            0x03 => {
                let imm = ((instruction as i32) >> 20) as u32;
                let addr = self.registers[rs1].wrapping_add(imm) as usize;

                if addr < self.memory.len() {
                    match funct3 {
                        0x0 => {
                            // LB (Load Byte Sign-Extended)
                            let val = self.memory[addr] as i8 as i32 as u32;
                            if rd != 0 {
                                self.registers[rd] = val;
                            }
                        }
                        0x1 => {
                            // LH (Load Halfword Sign-Extended)
                            if addr + 1 < self.memory.len() {
                                let bytes: [u8; 2] =
                                    self.memory[addr..addr + 2].try_into().unwrap();
                                let val = i16::from_le_bytes(bytes) as i32 as u32;
                                if rd != 0 {
                                    self.registers[rd] = val;
                                }
                            } else {
                                panic!("Memory read out of bounds at 0x{:X}", addr);
                            }
                        }
                        0x2 => {
                            // LW (Load Word)
                            if addr + 3 < self.memory.len() {
                                let bytes: [u8; 4] =
                                    self.memory[addr..addr + 4].try_into().unwrap();
                                let val = u32::from_le_bytes(bytes);
                                if rd != 0 {
                                    self.registers[rd] = val;
                                }
                            } else {
                                panic!("Memory read out of bounds at 0x{:X}", addr);
                            }
                        }
                        0x4 => {
                            // LBU (Load Byte Zero-Extended)
                            let val = self.memory[addr] as u32;
                            if rd != 0 {
                                self.registers[rd] = val;
                            }
                        }
                        0x5 => {
                            // LHU (Load Halfword Zero-Extended)
                            if addr + 1 < self.memory.len() {
                                let bytes: [u8; 2] =
                                    self.memory[addr..addr + 2].try_into().unwrap();
                                let val = u16::from_le_bytes(bytes) as u32;
                                if rd != 0 {
                                    self.registers[rd] = val;
                                }
                            } else {
                                panic!("Memory read out of bounds at 0x{:X}", addr);
                            }
                        }
                        _ => panic!("Unknown Load funct3: 0x{:X}", funct3),
                    }
                } else {
                    panic!("Memory read out of bounds at 0x{:X}", addr);
                }
            }

            // S-Type: Stores
            0x23 => {
                let imm5 = (instruction >> 7) & 0x1F;
                let imm7 = (instruction as i32) >> 25;
                let imm = ((imm7 << 5) | (imm5 as i32)) as u32;
                let addr = self.registers[rs1].wrapping_add(imm) as usize;

                if addr < self.memory.len() {
                    match funct3 {
                        0x0 => {
                            // SB (Store Byte)
                            self.memory[addr] = (self.registers[rs2] & 0xFF) as u8;
                        }
                        0x1 => {
                            // SH (Store Halfword)
                            if addr + 1 < self.memory.len() {
                                let bytes = (self.registers[rs2] as u16).to_le_bytes();
                                self.memory[addr..addr + 2].copy_from_slice(&bytes);
                            } else {
                                panic!("Memory write out of bounds at 0x{:X}", addr);
                            }
                        }
                        0x2 => {
                            // SW (Store Word)
                            if addr + 3 < self.memory.len() {
                                let bytes = self.registers[rs2].to_le_bytes();
                                self.memory[addr..addr + 4].copy_from_slice(&bytes);
                            } else {
                                panic!("Memory write out of bounds at 0x{:X}", addr);
                            }
                        }
                        _ => panic!("Unknown Store funct3: 0x{:X}", funct3),
                    }
                } else {
                    panic!("Memory write out of bounds at 0x{:X}", addr);
                }
            }

            // I-Type: ALU Ops
            0x13 => {
                let imm = ((instruction as i32) >> 20) as u32;
                let shamt = imm & 0x1F;

                let result = match funct3 {
                    0x0 => self.registers[rs1].wrapping_add(imm), // ADDI
                    0x2 => {
                        if (self.registers[rs1] as i32) < (imm as i32) {
                            1
                        } else {
                            0
                        }
                    } // SLTI
                    0x3 => {
                        if self.registers[rs1] < imm {
                            1
                        } else {
                            0
                        }
                    } // SLTIU
                    0x4 => self.registers[rs1] ^ imm,             // XORI
                    0x6 => self.registers[rs1] | imm,             // ORI
                    0x7 => self.registers[rs1] & imm,             // ANDI
                    0x1 => self.registers[rs1] << shamt,          // SLLI
                    0x5 => {
                        if (instruction >> 30) & 1 == 1 {
                            // SRAI (Arithmetic right shift propagates sign bit)
                            ((self.registers[rs1] as i32) >> shamt) as u32
                        } else {
                            // SRLI (Logical right shift pads with zeroes)
                            self.registers[rs1] >> shamt
                        }
                    }
                    _ => panic!("Unknown I-Type funct3: 0x{:X}", funct3),
                };

                if rd != 0 {
                    self.registers[rd] = result;
                }
            }

            // R-Type: ALU Ops
            0x33 => {
                let val1 = self.registers[rs1];
                let val2 = self.registers[rs2];

                let result = match (funct3, funct7) {
                    (0x0, 0x00) => val1.wrapping_add(val2), // ADD
                    (0x0, 0x20) => val1.wrapping_sub(val2), // SUB
                    (0x1, 0x00) => val1 << (val2 & 0x1F),   // SLL
                    (0x2, 0x00) => {
                        if (val1 as i32) < (val2 as i32) {
                            1
                        } else {
                            0
                        }
                    } // SLT
                    (0x3, 0x00) => {
                        if val1 < val2 {
                            1
                        } else {
                            0
                        }
                    } // SLTU
                    (0x4, 0x00) => val1 ^ val2,             // XOR
                    (0x5, 0x00) => val1 >> (val2 & 0x1F),   // SRL
                    (0x5, 0x20) => ((val1 as i32) >> (val2 & 0x1F)) as u32, // SRA
                    (0x6, 0x00) => val1 | val2,             // OR
                    (0x7, 0x00) => val1 & val2,             // AND
                    (0x0, 0x01) => val1.wrapping_mul(val2), // MUL (Lower 32 bits)
                    (0x1, 0x01) => {
                        // MULH (Upper 32 bits, signed x signed)
                        let res = (val1 as i32 as i64).wrapping_mul(val2 as i32 as i64);
                        (res >> 32) as u32
                    }
                    (0x2, 0x01) => {
                        // MULHSU (Upper 32 bits, signed x unsigned)
                        let res = (val1 as i32 as i64).wrapping_mul(val2 as u64 as i64);
                        (res >> 32) as u32
                    }
                    (0x3, 0x01) => {
                        // MULHU (Upper 32 bits, unsigned x unsigned)
                        let res = (val1 as u64).wrapping_mul(val2 as u64);
                        (res >> 32) as u32
                    }

                    // RV32M: Division & Remainder
                    (0x4, 0x01) => {
                        // DIV (Signed Division)
                        if val2 == 0 {
                            u32::MAX // RISC-V spec: div by zero results in -1
                        } else {
                            let (res, _) = (val1 as i32).overflowing_div(val2 as i32);
                            res as u32
                        }
                    }
                    (0x5, 0x01) => {
                        // DIVU (Unsigned Division)
                        if val2 == 0 {
                            u32::MAX
                        } else {
                            val1 / val2 // Safe from overflow panic in unsigned math
                        }
                    }
                    (0x6, 0x01) => {
                        // REM (Signed Remainder)
                        if val2 == 0 {
                            val1 // RISC-V spec: rem by zero results in numerator
                        } else {
                            let (res, _) = (val1 as i32).overflowing_rem(val2 as i32);
                            res as u32
                        }
                    }
                    (0x7, 0x01) => {
                        // REMU (Unsigned Remainder)
                        if val2 == 0 { val1 } else { val1 % val2 }
                    }
                    _ => panic!(
                        "Unknown R-Type funct3: 0x{:X}, funct7: 0x{:X}",
                        funct3, funct7
                    ),
                };

                if rd != 0 {
                    self.registers[rd] = result;
                }
            }

            // System: FENCE, ECALL, EBREAK
            0x0F => {
                // FENCE: No-op for this standard sequential emulator
            }
            0x73 => {
                let func12 = (instruction >> 20) & 0xFFF;
                match func12 {
                    0x000 => {
                        // ECALL
                        let syscall_id = self.registers[17];
                        let a0 = self.registers[10];

                        match syscall_id {
                            1 => {
                                self.stdout.push_str(&a0.to_string());
                            }
                            4 => {
                                // Print String
                                let mut string_bytes = Vec::new();
                                let mut addr = a0 as usize;
                                while addr < self.memory.len() && self.memory[addr] != 0 {
                                    string_bytes.push(self.memory[addr]);
                                    addr += 1;
                                }
                                if let Ok(parsed_string) = String::from_utf8(string_bytes) {
                                    self.stdout.push_str(&parsed_string);
                                }
                            }
                            5 => {
                                // Read Integer
                                self.input_mode = InputMode::Integer;
                            }
                            8 => {
                                // Read String
                                self.input_mode = InputMode::String;
                                // Note: JS will pass the string back, and we will write it
                                // starting at address `a0`, up to `a1` bytes max.
                            }
                            9 => {
                                // sbrk (Allocate Memory)
                                let allocation_size = a0 as usize;
                                let current_break = self.heap_pointer;

                                // Check if we have enough memory left
                                // (Assuming the stack grows down from the very top of memory)
                                if current_break + allocation_size >= self.memory.len() {
                                    // Out of memory! Standard behavior is to return -1 in a0
                                    self.registers[10] = (-1i32) as u32;
                                } else {
                                    // Advance the heap pointer
                                    self.heap_pointer += allocation_size;
                                    // Return the starting address of the new block in a0
                                    self.registers[10] = current_break as u32;
                                }
                            }
                            10 => {
                                // Exit
                                self.is_halted = true;
                                self.stdout
                                    .push_str("\n-- program is finished running (0) --\n");
                            }
                            11 => {
                                // Print Character
                                let char_val = (a0 as u8) as char;
                                self.stdout.push(char_val);
                            }
                            12 => {
                                // Read Character
                                self.input_mode = InputMode::Character;
                            }
                            _ => panic!(
                                "Unsupported System Call ID: {} at PC: {}",
                                syscall_id, self.pc
                            ),
                        }
                    }
                    0x001 => {
                        // EBREAK
                        self.is_halted = true;
                        self.stdout
                            .push_str("\n-- program is finished running (0) --\n");
                    }
                    _ => panic!("Unknown SYSTEM instruction: 0x{:X}", func12),
                }
            }

            _ => {
                self.is_halted = true;
                self.stdout
                    .push_str("\n-- program is finished running (0) --\n");
                return 0;
            }
        }

        // Assign the correctly routed PC to enforce jump/branch evaluation logic
        self.pc = next_pc;
        instruction
    }

    pub fn load_program(&mut self, program: &AssembledProgram) {
        self.pc = 0;
        self.registers = [0; 32];
        self.registers[2] = self.memory.len() as u32;
        self.is_halted = false;
        self.program_size = program.code().len() * 4;
        // 1. Copy text instructions into memory starting at 0x0
        for (i, instruction_code) in program.code().iter().enumerate() {
            let bytes = instruction_code.instruction().to_le_bytes();
            let addr = i * 4;
            self.memory[addr..addr + 4].copy_from_slice(&bytes);
        }
        // 2. Copy data bytes into memory starting at 0x10000
        let data_start = 0x10000;
        let data = program.data();
        self.memory[data_start..data_start + data.len()].copy_from_slice(&data);
    }

    pub fn get_register(&mut self, index: usize) -> u32 {
        if index < 32 {
            return self.registers[index];
        }
        0
    }

    pub fn get_pc(&mut self) -> u32 {
        self.pc
    }

    pub fn flush_stdout(&mut self) -> String {
        std::mem::take(&mut self.stdout)
    }

    pub fn clear_stdout(&mut self) {
        self.stdout.clear();
    }

    pub fn provide_integer_input(&mut self, data: u32) {
        if self.input_mode == InputMode::Integer {
            self.registers[10] = data; // Place int in a0
            self.input_mode = InputMode::None;
        }
    }

    pub fn provide_char_input(&mut self, char_code: u8) {
        if self.input_mode == InputMode::Character {
            self.registers[10] = char_code as u32; // Place char in a0
            self.input_mode = InputMode::None;
        }
    }

    pub fn provide_string_input(&mut self, input_str: &str) {
        if self.input_mode == InputMode::String {
            let a0 = self.registers[10] as usize;
            let a1 = self.registers[11] as usize; // Max buffer length

            let bytes = input_str.as_bytes();
            let limit = std::cmp::min(bytes.len(), a1.saturating_sub(1)); // Save room for null terminator

            // Write characters to memory
            for i in 0..limit {
                if a0 + i < self.memory.len() {
                    self.memory[a0 + i] = bytes[i];
                }
            }

            // Null terminate the string
            if a0 + limit < self.memory.len() {
                self.memory[a0 + limit] = 0;
            }

            self.input_mode = InputMode::None;
        }
    }
}

#[cfg(test)]
#[path = "cpu_tests.rs"]
mod cpu_tests;
