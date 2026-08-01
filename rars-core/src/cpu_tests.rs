use super::*;
use crate::assembler::assemble;
use crate::encoders::*;

fn run_cpu_test_steps(source: &str, steps: usize, final_registers: &[(usize, u32)]) {
    let u32_code = assemble(source).expect("Failed to assemble test source");

    let mut cpu = RiscvCpu::new();
    cpu.load_program(&u32_code);

    for _ in 0..steps {
        cpu.step();
    }

    for &(reg, val) in final_registers {
        assert_eq!(
            cpu.get_register(reg),
            val,
            "Register x{} mismatch. CPU state: PC={}",
            reg,
            cpu.get_pc()
        );
    }
}

fn run_cpu_test(source: &str, final_registers: &[(usize, u32)]) {
    let u32_code = assemble(source).unwrap();
    run_cpu_test_steps(source, u32_code.len(), final_registers);
}

fn run_raw_test(u32_code: &[u32], steps: usize, final_registers: &[(usize, u32)]) {
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&u32_code);
    for _ in 0..steps {
        cpu.step();
    }
    for &(reg, val) in final_registers {
        assert_eq!(cpu.get_register(reg), val, "Register x{} mismatch.", reg);
    }
}

fn run_memory_test(source: &str, final_registers: &[(usize, u32)], final_memory: &[(usize, u8)]) {
    let u32_code = assemble(source).expect("Failed to assemble test source");

    let mut cpu = RiscvCpu::new();
    cpu.load_program(&u32_code);

    for _ in 0..u32_code.len() {
        cpu.step();
    }

    for &(reg, val) in final_registers {
        assert_eq!(cpu.get_register(reg), val, "Register x{} mismatch", reg);
    }

    for &(addr, val) in final_memory {
        assert_eq!(cpu.memory[addr], val, "Memory at 0x{:X} mismatch", addr);
    }
}

// 1. U-Type Instructions
#[test]
fn test_lui() {
    run_cpu_test("lui x1, 5", &[(1, 5 << 12)]);
}

#[test]
fn test_auipc() {
    // pc starts at 0. auipc x1, 1 => x1 = 0 + (1 << 12)
    run_cpu_test("auipc x1, 1", &[(1, 0x1000)]);
}

// 2. Jumps
#[test]
fn test_jal() {
    // jal x1, 8 (jump forward 8 bytes, skipping one instruction)
    run_cpu_test_steps(
        "jal x1, skip\n\
         addi x2, x0, 1\n\
         skip:\n\
         addi x3, x0, 1",
        2,
        &[(1, 4), (2, 0), (3, 1)], // x2 remains 0 because the first addi is skipped
    );
}

#[test]
fn test_jalr() {
    // jalr x2, 0(x1)
    run_cpu_test_steps(
        "addi x1, x0, 12\n\
         jalr x2, 0(x1)\n\
         addi x3, x0, 1\n\
         addi x4, x0, 1",
        3,
        &[(1, 12), (2, 8), (3, 0), (4, 1)], // x3 is skipped
    );
}

#[test]
fn test_jr() {
    // jr x1 -> jalr x0, 0(x1)
    run_cpu_test_steps(
        "addi x1, x0, 12\n\
         jr x1\n\
         addi x3, x0, 1\n\
         addi x4, x0, 1",
        3,
        &[(1, 12), (3, 0), (4, 1)], // x3 is skipped
    );
}

// 3. Branches
#[test]
fn test_beq() {
    run_cpu_test_steps(
        "addi x1, x0, 5\n\
         addi x2, x0, 5\n\
         beq x1, x2, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        4,
        &[(3, 0), (4, 1)],
    );
}

#[test]
fn test_bne() {
    run_cpu_test_steps(
        "addi x1, x0, 5\n\
         addi x2, x0, 6\n\
         bne x1, x2, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        4,
        &[(3, 0), (4, 1)],
    );
}

#[test]
fn test_blt() {
    run_cpu_test_steps(
        "addi x1, x0, -1\n\
         addi x2, x0, 5\n\
         blt x1, x2, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        4,
        &[(3, 0), (4, 1)],
    );
}

#[test]
fn test_bge() {
    run_cpu_test_steps(
        "addi x1, x0, 5\n\
         addi x2, x0, -1\n\
         bge x1, x2, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        4,
        &[(3, 0), (4, 1)],
    );
}

#[test]
fn test_ble() {
    // 5 <= 5 should branch
    run_cpu_test_steps(
        "addi x1, x0, 5\n\
         addi x2, x0, 5\n\
         ble x1, x2, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        4,
        &[(3, 0), (4, 1)],
    );
}

#[test]
fn test_bltu() {
    let mut code = assemble("addi x1, x0, 5\naddi x2, x0, -1").unwrap();
    // bltu x1, x2, 8 (opcode 0x63, funct3 0x6)
    code.push(encode_b_type(0x63, 0x6, 1, 2, 8));
    let mut tail = assemble("addi x3, x0, 1\naddi x4, x0, 1").unwrap();
    code.append(&mut tail);

    run_raw_test(&code, 4, &[(3, 0), (4, 1)]);
}

#[test]
fn test_bgeu() {
    let mut code = assemble("addi x1, x0, -1\naddi x2, x0, 5").unwrap();
    // bgeu x1, x2, 8 (opcode 0x63, funct3 0x7)
    code.push(encode_b_type(0x63, 0x7, 1, 2, 8));
    let mut tail = assemble("addi x3, x0, 1\naddi x4, x0, 1").unwrap();
    code.append(&mut tail);

    run_raw_test(&code, 4, &[(3, 0), (4, 1)]);
}

// 4. Memory Loads & Stores
#[test]
fn test_store_load_byte() {
    run_memory_test(
        "addi x1, x0, 0x100\n\
         addi x2, x0, -5\n\
         sb x2, 0(x1)\n\
         lb x3, 0(x1)",
        &[(3, 0xFFFFFFFB)],
        &[(0x100, 0xFB)],
    );

    // lbu x4, 0(x1)
    let mut code = assemble("addi x1, x0, 0x100\naddi x2, x0, -5\nsb x2, 0(x1)").unwrap();
    code.push(encode_i_type(0x03, 4, 0x4, 1, 0)); // lbu x4, 0(x1)
    run_raw_test(&code, 4, &[(4, 0xFB)]);
}

#[test]
fn test_store_load_halfword() {
    run_memory_test(
        "addi x1, x0, 0x100\n\
         lui x2, 0x12\n\
         addi x2, x2, 0x345\n\
         sh x2, 0(x1)\n\
         lh x3, 0(x1)",
        &[(3, 0x2345)],
        &[(0x100, 0x45), (0x101, 0x23)],
    );

    // lhu x4, 0(x1)
    let mut code = assemble("addi x1, x0, 0x100\naddi x2, x0, -1\nsh x2, 0(x1)").unwrap(); // x2 = -1 (0xFFFFFFFF)
    code.push(encode_i_type(0x03, 4, 0x5, 1, 0)); // lhu x4, 0(x1)
    run_raw_test(&code, 4, &[(4, 0xFFFF)]);
}

#[test]
fn test_store_load_word() {
    run_memory_test(
        "addi x1, x0, 0x100\n\
         lui x2, 0x12345\n\
         addi x2, x2, 0x678\n\
         sw x2, 0(x1)\n\
         lw x3, 0(x1)",
        &[(3, 0x12345678)],
        &[(0x100, 0x78), (0x101, 0x56), (0x102, 0x34), (0x103, 0x12)],
    );
}

// 5. I-Type ALU
#[test]
fn test_addi() {
    run_cpu_test("addi x1, x0, 5", &[(1, 5)]);
    run_cpu_test("addi x1, x0, -5", &[(1, 0xFFFFFFFB)]);
}

#[test]
fn test_slti() {
    run_cpu_test("addi x1, x0, -5\nslti x2, x1, 0", &[(2, 1)]);
    run_cpu_test("addi x1, x0, 5\nslti x2, x1, 0", &[(2, 0)]);
}

#[test]
fn test_sltiu() {
    run_cpu_test("addi x1, x0, -5\nsltiu x2, x1, 10", &[(2, 0)]);
    run_cpu_test("addi x1, x0, 5\nsltiu x2, x1, 10", &[(2, 1)]);
}

#[test]
fn test_xori_ori_andi() {
    run_cpu_test("addi x1, x0, 5\nxori x2, x1, 3", &[(2, 6)]);
    run_cpu_test("addi x1, x0, 5\nori x2, x1, 3", &[(2, 7)]);
    run_cpu_test("addi x1, x0, 5\nandi x2, x1, 3", &[(2, 1)]);
}

#[test]
fn test_shifts_imm() {
    run_cpu_test("addi x1, x0, 5\nslli x2, x1, 2", &[(2, 20)]);
    run_cpu_test("addi x1, x0, 20\nsrli x2, x1, 2", &[(2, 5)]);
    run_cpu_test("addi x1, x0, -20\nsrai x2, x1, 2", &[(2, 0xFFFFFFFB)]); // -5
}

// 6. R-Type ALU
#[test]
fn test_add_sub() {
    run_cpu_test("addi x1, x0, 5\naddi x2, x0, 3\nadd x3, x1, x2", &[(3, 8)]);
    run_cpu_test("addi x1, x0, 5\naddi x2, x0, 3\nsub x3, x1, x2", &[(3, 2)]);
}

#[test]
fn test_sll_srl_sra() {
    run_cpu_test("addi x1, x0, 5\naddi x2, x0, 2\nsll x3, x1, x2", &[(3, 20)]);
    run_cpu_test("addi x1, x0, 20\naddi x2, x0, 2\nsrl x3, x1, x2", &[(3, 5)]);
    run_cpu_test(
        "addi x1, x0, -20\naddi x2, x0, 2\nsra x3, x1, x2",
        &[(3, 0xFFFFFFFB)],
    ); // -5
}

#[test]
fn test_slt_sltu() {
    run_cpu_test("addi x1, x0, -5\naddi x2, x0, 5\nslt x3, x1, x2", &[(3, 1)]);
    run_cpu_test(
        "addi x1, x0, -5\naddi x2, x0, 5\nsltu x3, x1, x2",
        &[(3, 0)],
    );
}

#[test]
fn test_xor_or_and() {
    run_cpu_test("addi x1, x0, 5\naddi x2, x0, 3\nxor x3, x1, x2", &[(3, 6)]);
    run_cpu_test("addi x1, x0, 5\naddi x2, x0, 3\nor x3, x1, x2", &[(3, 7)]);
    run_cpu_test("addi x1, x0, 5\naddi x2, x0, 3\nand x3, x1, x2", &[(3, 1)]);
}

// 7. M-Extension (Multiplication/Division)
#[test]
fn test_mul() {
    let mut code = assemble("addi x1, x0, 5\naddi x2, x0, 3").unwrap();
    code.push(encode_r_type(0x33, 3, 0x0, 1, 2, 0x01)); // mul x3, x1, x2
    run_raw_test(&code, 3, &[(3, 15)]);

    let mut code2 = assemble("addi x1, x0, -5\naddi x2, x0, 3").unwrap();
    code2.push(encode_r_type(0x33, 3, 0x0, 1, 2, 0x01)); // mul x3, x1, x2
    run_raw_test(&code2, 3, &[(3, 0xFFFFFFF1)]); // -15
}

#[test]
fn test_mulh() {
    // 0x7FFFFFFF * 0x7FFFFFFF = 0x3FFFFFFF 00000001 -> upper half is 0x3FFFFFFF
    let mut code = assemble("lui x1, 0x80000\naddi x1, x1, -1").unwrap();
    code.push(encode_r_type(0x33, 3, 0x1, 1, 1, 0x01)); // mulh x3, x1, x1
    run_raw_test(&code, 3, &[(3, 0x3FFFFFFF)]);
}

#[test]
fn test_mulhsu_mulhu() {
    // x1 = -1 (0xFFFFFFFF), x2 = 2
    let mut code = assemble("addi x1, x0, -1\naddi x2, x0, 2").unwrap();

    // mulhsu x3, x1, x2 -> (-1) * 2 = -2. Upper 32 bits of -2 as 64-bit is 0xFFFFFFFF
    code.push(encode_r_type(0x33, 3, 0x2, 1, 2, 0x01));

    // mulhu x4, x1, x2 -> 0xFFFFFFFF * 2 = 0x1FFFFFFFE. Upper 32 bits is 0x1.
    code.push(encode_r_type(0x33, 4, 0x3, 1, 2, 0x01));

    run_raw_test(&code, 4, &[(3, 0xFFFFFFFF), (4, 1)]);
}

#[test]
fn test_div_rem() {
    let mut code = assemble("addi x1, x0, 17\naddi x2, x0, 5").unwrap();
    code.push(encode_r_type(0x33, 3, 0x4, 1, 2, 0x01)); // div x3, x1, x2
    code.push(encode_r_type(0x33, 4, 0x6, 1, 2, 0x01)); // rem x4, x1, x2
    run_raw_test(&code, 4, &[(3, 3), (4, 2)]);

    let mut code2 = assemble("addi x1, x0, -17\naddi x2, x0, 5").unwrap();
    code2.push(encode_r_type(0x33, 3, 0x4, 1, 2, 0x01)); // div x3, x1, x2
    code2.push(encode_r_type(0x33, 4, 0x6, 1, 2, 0x01)); // rem x4, x1, x2
    run_raw_test(&code2, 4, &[(3, 0xFFFFFFFD), (4, 0xFFFFFFFE)]); // -3, -2
}

#[test]
fn test_divu_remu() {
    let mut code = assemble("addi x1, x0, 17\naddi x2, x0, 5").unwrap();
    code.push(encode_r_type(0x33, 3, 0x5, 1, 2, 0x01)); // divu x3, x1, x2
    code.push(encode_r_type(0x33, 4, 0x7, 1, 2, 0x01)); // remu x4, x1, x2
    run_raw_test(&code, 4, &[(3, 3), (4, 2)]);
}

// 8. System Instructions
#[test]
fn test_ecall() {
    // Print Integer (syscall 1). The value is in a0 (x10).
    run_cpu_test(
        "addi x17, x0, 1\naddi x10, x0, 42\necall",
        &[(17, 1), (10, 42)],
    );

    // Exit (syscall 10)
    let u32_code = assemble("addi x17, x0, 10\necall").unwrap();
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&u32_code);
    cpu.step();
    cpu.step();
    assert_eq!(cpu.is_halted, true);
}

#[test]
fn test_ecall_io_state() {
    // Read Integer (syscall 5) sets input_mode to Integer
    let u32_code = assemble("addi x17, x0, 5\necall").unwrap();
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&u32_code);
    cpu.step();
    cpu.step();
    assert_eq!(cpu.input_mode, InputMode::Integer);

    // Test providing input
    cpu.provide_integer_input(1337);
    assert_eq!(cpu.get_register(10), 1337);
    assert_eq!(cpu.input_mode, InputMode::None);
}

#[test]
fn test_sbrk() {
    // sbrk (syscall 9) allocates memory. a0 (x10) contains size, returns old heap ptr in a0
    // Initial heap pointer is 0x20000 (128KB). Let's request 16 bytes.
    let u32_code = assemble("addi x17, x0, 9\naddi x10, x0, 16\necall").unwrap();
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&u32_code);
    cpu.step();
    cpu.step();
    cpu.step();

    assert_eq!(
        cpu.get_register(10),
        0x20000,
        "Should return old heap pointer"
    );
    assert_eq!(
        cpu.heap_pointer,
        0x20000 + 16,
        "Heap pointer should have advanced by 16 bytes"
    );
}

#[test]
fn test_ebreak() {
    let u32_code = assemble("ebreak").unwrap();
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&u32_code);
    cpu.step();
    assert_eq!(cpu.is_halted, true);
}

#[test]
fn test_jal_syntax() {
    let source = "
        jal target
        jal t0, target2
    target:
        nop
    target2:
        nop
    ";
    let u32_code = assemble(source).unwrap();
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&u32_code);

    // Step 1: jal target -> jumps to PC=8, sets ra (x1) = 4
    cpu.step();
    assert_eq!(cpu.get_register(1), 4);
    assert_eq!(cpu.get_pc(), 8);

    // Step 2: jal t0, target2 -> jumps to PC=12, sets t0 (x5) = 12
    cpu.step();
    assert_eq!(cpu.get_register(5), 12);
    assert_eq!(cpu.get_pc(), 12);
}
