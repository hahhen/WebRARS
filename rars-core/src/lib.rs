use wasm_bindgen::prelude::*;

// Exposing the CPU to JS
#[wasm_bindgen]
pub struct RiscvCpu {
    registers: [u32; 32],
    pc: u32,
    memory: Vec<u8>,
}

#[wasm_bindgen]
impl RiscvCpu {
    // Constructor for JS
    #[wasm_bindgen(constructor)]
    pub fn new() -> RiscvCpu {
        RiscvCpu {
            registers: [0; 32],
            pc: 0,
            memory: vec![0; 1024 * 1024],
        }
    }

    // Next step in PC
    pub fn step(&mut self) -> u32 {
        let pc: usize = self.pc as usize;
        let instruction_bytes: [u8; 4] = self.memory[pc..pc+4].try_into().unwrap();
        let instruction: u32 = u32::from_le_bytes(instruction_bytes);
        self.pc += 4;

        let opcode: u32 = instruction & 0x7F;

        match opcode {
            0x13 => { // I-Type instruction
                let rd: usize = ((instruction >> 7) & 0x1F) as usize;
                let funct3: u32 = (instruction >> 12) & 0x7;
                let rs1: usize = ((instruction >> 15) & 0x1F) as usize;
                let imm: u32 = ((instruction as i32) >> 20) as u32;

                match funct3 {
                    0x0 => { // addi
                        let result = self.registers[rs1].wrapping_add(imm);
                        if rd != 0 {
                            self.registers[rd] = result;
                        }
                    },
                    _ => {

                    }
                }
            },
            _ => {

            }
        }

        instruction
    }

    pub fn load_program(&mut self, program: &[u8]) {
        let len: usize = program.len();
        self.memory[..len].copy_from_slice(program);
    }

    pub fn get_register(&mut self, index:usize) -> u32 {
        if index < 32 {
            return self.registers[index]
        }
        0
    }

    pub fn get_pc(&mut self) -> u32 {
        self.pc
    }

    pub fn assemble(&mut self, source_code: &str) -> Result<(), String>{
        if source_code.trim().is_empty() {
            return Err("Error: Source code is empty.".into());
        }

        self.pc = 0;
        self.registers = [0; 32];

        Ok(())
    }
}