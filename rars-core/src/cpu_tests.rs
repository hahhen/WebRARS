use super::*;
use crate::assembler::assemble;

fn run_cpu_test_steps(source: &str, steps: usize, final_registers: &[(usize, u32)]) {
    let program = assemble(source).expect("Failed to assemble test source");

    let mut cpu = RiscvCpu::new();
    cpu.load_program(&program);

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
    let program = assemble(source).unwrap();
    run_cpu_test_steps(source, program.code().len(), final_registers);
}

fn run_memory_test(source: &str, final_registers: &[(usize, u32)], final_memory: &[(usize, u8)]) {
    let program = assemble(source).expect("Failed to assemble test source");

    let mut cpu = RiscvCpu::new();
    cpu.load_program(&program);

    for _ in 0..program.code().len() {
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
         addi x4, x0, 1\n\
         skip:\n\
         addi x3, x0, 1",
        2,
        &[(1, 4), (4, 0), (3, 1)], // x4 remains 0 because the first addi is skipped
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
fn test_bgt() {
    // 5 > 2 should branch
    run_cpu_test_steps(
        "addi x1, x0, 5\n\
         addi x2, x0, 2\n\
         bgt x1, x2, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        4,
        &[(3, 0), (4, 1)],
    );

    // 2 > 5 should NOT branch
    run_cpu_test_steps(
        "addi x1, x0, 2\n\
         addi x2, x0, 5\n\
         bgt x1, x2, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        5,
        &[(3, 1), (4, 1)],
    );
}

#[test]
fn test_bgtu() {
    // 5 > 2 unsigned should branch
    run_cpu_test_steps(
        "addi x1, x0, 5\n\
         addi x2, x0, 2\n\
         bgtu x1, x2, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        4,
        &[(3, 0), (4, 1)],
    );
}

#[test]
fn test_bltu() {
    run_cpu_test_steps(
        "addi x1, x0, 5\n\
         addi x2, x0, -1\n\
         bltu x1, x2, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        4,
        &[(3, 0), (4, 1)],
    );
}

#[test]
fn test_bgeu() {
    run_cpu_test_steps(
        "addi x1, x0, -1\n\
         addi x2, x0, 5\n\
         bgeu x1, x2, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        4,
        &[(3, 0), (4, 1)],
    );
}

#[test]
fn test_bnez() {
    // x1 != 0 should branch
    run_cpu_test_steps(
        "addi x1, x0, 5\n\
         bnez x1, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        3,
        &[(3, 0), (4, 1)],
    );

    // x1 == 0 should NOT branch
    run_cpu_test_steps(
        "addi x1, x0, 0\n\
         bnez x1, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        4,
        &[(3, 1), (4, 1)],
    );
}

#[test]
fn test_beqz() {
    // x1 == 0 should branch
    run_cpu_test_steps(
        "addi x1, x0, 0\n\
         beqz x1, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        3,
        &[(3, 0), (4, 1)],
    );

    // x1 != 0 should NOT branch
    run_cpu_test_steps(
        "addi x1, x0, 5\n\
         beqz x1, skip\n\
         addi x3, x0, 1\n\
         skip:\n\
         addi x4, x0, 1",
        4,
        &[(3, 1), (4, 1)],
    );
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

    run_cpu_test(
        "addi x1, x0, 0x100\n\
         addi x2, x0, -5\n\
         sb x2, 0(x1)\n\
         lbu x4, 0(x1)",
        &[(4, 0xFB)],
    );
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

    run_cpu_test(
        "addi x1, x0, 0x100\n\
         addi x2, x0, -1\n\
         sh x2, 0(x1)\n\
         lhu x4, 0(x1)",
        &[(4, 0xFFFF)],
    );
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
    run_cpu_test(
        "addi x1, x0, 5\n\
         addi x2, x0, 3\n\
         mul x3, x1, x2",
        &[(3, 15)],
    );

    run_cpu_test(
        "addi x1, x0, -5\n\
         addi x2, x0, 3\n\
         mul x3, x1, x2",
        &[(3, 0xFFFFFFF1)], // -15
    );
}

#[test]
fn test_mulh() {
    // 0x7FFFFFFF * 0x7FFFFFFF = 0x3FFFFFFF 00000001 -> upper half is 0x3FFFFFFF
    run_cpu_test(
        "lui x1, 0x80000\n\
         addi x1, x1, -1\n\
         mulh x3, x1, x1",
        &[(3, 0x3FFFFFFF)],
    );
}

#[test]
fn test_mulhsu_mulhu() {
    run_cpu_test(
        "addi x1, x0, -1\n\
         addi x2, x0, 2\n\
         mulhsu x3, x1, x2\n\
         mulhu x4, x1, x2",
        &[(3, 0xFFFFFFFF), (4, 1)],
    );
}

#[test]
fn test_div_rem() {
    run_cpu_test(
        "addi x1, x0, 17\n\
         addi x2, x0, 5\n\
         div x3, x1, x2\n\
         rem x4, x1, x2",
        &[(3, 3), (4, 2)],
    );

    run_cpu_test(
        "addi x1, x0, -17\n\
         addi x2, x0, 5\n\
         div x3, x1, x2\n\
         rem x4, x1, x2",
        &[(3, 0xFFFFFFFD), (4, 0xFFFFFFFE)], // -3, -2
    );
}

#[test]
fn test_divu_remu() {
    run_cpu_test(
        "addi x1, x0, 17\n\
         addi x2, x0, 5\n\
         divu x3, x1, x2\n\
         remu x4, x1, x2",
        &[(3, 3), (4, 2)],
    );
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
    let program = assemble("addi x17, x0, 10\necall").unwrap();
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&program);
    cpu.step();
    cpu.step();
    assert_eq!(cpu.is_halted, true);
}

#[test]
fn test_ecall_io_state() {
    // Read Integer (syscall 5) sets input_mode to Integer
    let program = assemble("addi x17, x0, 5\necall").unwrap();
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&program);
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
    let program = assemble("addi x17, x0, 9\naddi x10, x0, 16\necall").unwrap();
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&program);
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
    let program = assemble("ebreak").unwrap();
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&program);
    cpu.step();
    assert_eq!(cpu.is_halted, true);
}

#[test]
fn test_jal_syntax() {
    let source = "
        jal target
        nop
    target:
        jal t0, target2
    target2:
        nop
    ";
    let program = assemble(source).unwrap();
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&program);

    // Step 1: jal target -> jumps to PC=8, sets ra (x1) = 4
    cpu.step();
    assert_eq!(cpu.get_register(1), 4);
    assert_eq!(cpu.get_pc(), 8);

    // Step 2: jal t0, target2 -> jumps to PC=12, sets t0 (x5) = 12
    cpu.step();
    assert_eq!(cpu.get_register(5), 12);
    assert_eq!(cpu.get_pc(), 12);
}

#[test]
fn test_li_large_immediate() {
    run_cpu_test(
        "li x1, 4096\n\
         li x2, 1000000\n\
         li x3, 0x12345678\n\
         li x4, -1000000",
        &[
            (1, 4096),
            (2, 1000000),
            (3, 0x12345678),
            (4, (-1000000i32) as u32),
        ],
    );
}

#[test]
fn test_space_and_align() {
    let source = "
    .data
        hdr: .string \"hi\"
        .align 2
        buf: .space 16
    .text
        la x1, buf
    ";
    let program = assemble(source).unwrap();
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&program);
    cpu.step(); // lui
    cpu.step(); // addi
    assert_eq!(cpu.get_register(1) % 4, 0, "buf should be 4-byte aligned");
}

#[test]
fn test_user_stress_suite() {
    let source = r#"
.data
    hdr_msg:   .string "========================================\n  STARTING WEB RARS STRESS TEST SUITE\n========================================\n\n"
    math_msg:  .string "[1/3] Running CPU Math & Logic Loop (100 iterations)... "
    mem_msg:   .string "[2/3] Running Memory Read/Write & Unaligned Stress... "
    rec_msg:   .string "[3/3] Running Deep Stack Recursion (Fibonacci 10)... "
    pass_msg:  .string "DONE!\n"
    res_msg:   .string "  --> Result: "
    nl:        .string "\n"

    .align 2
    mem_buffer: .space 1024

.text
.globl main

main:
    la a0, hdr_msg
    li a7, 4
    ecall

    la a0, math_msg
    li a7, 4
    ecall

    li t0, 100     # Counter
    li t1, 0x12345678

math_loop:
    add   t1, t1, t0
    xori  t1, t1, -1
    slli  t2, t1, 3
    srli  t2, t2, 1
    sub   t1, t1, t2
    mul   t1, t1, t0
    
    addi  t0, t0, -1
    bnez  t0, math_loop

    la a0, pass_msg
    li a7, 4
    ecall

    la a0, mem_msg
    li a7, 4
    ecall

    la s0, mem_buffer
    li s1, 256        # 256 words = 1024 bytes

    mv t0, s0
    mv t1, zero
mem_write:
    sw    t1, 0(t0)
    addi  t0, t0, 4
    addi  t1, t1, 1
    blt   t1, s1, mem_write

    mv t0, s0
    li t1, 1024
    li t2, 0            # Running checksum
mem_read:
    lbu   t3, 0(t0)
    add   t2, t2, t3
    addi  t0, t0, 1
    addi  t1, t1, -1
    bnez  t1, mem_read

    la a0, pass_msg
    li a7, 4
    ecall

    la a0, rec_msg
    li a7, 4
    ecall

    li a0, 10          # Fib(10) = 55
    jal ra, fibonacci
    mv s2, a0          # Store result in s2

    la a0, pass_msg
    li a7, 4
    ecall

    la a0, res_msg
    li a7, 4
    ecall

    mv a0, s2          # Load result to print integer
    li a7, 1           # Syscall: PrintInt
    ecall

    la a0, nl
    li a7, 4
    ecall

    li a7, 10          # Syscall: Exit
    ecall

fibonacci:
    li t0, 1
    ble a0, t0, fib_base

    addi sp, sp, -16
    sw   ra, 12(sp)
    sw   s0, 8(sp)
    sw   s1, 4(sp)

    mv   s0, a0

    addi a0, s0, -1
    jal  ra, fibonacci
    mv   s1, a0

    addi a0, s0, -2
    jal  ra, fibonacci
    
    add  a0, a0, s1

    lw   s1, 4(sp)
    lw   s0, 8(sp)
    lw   ra, 12(sp)
    addi sp, sp, 16
    ret

fib_base:
    ret
"#;
    let program = assemble(source).unwrap();
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&program);
    let mut steps = 0;
    while !cpu.is_halted && steps < 1_000_000 {
        cpu.step();
        steps += 1;
    }
    assert_eq!(cpu.is_halted, true, "Program should finish executing");
    assert_eq!(cpu.get_register(18), 55, "Fib(10) should be 55");
}

#[test]
fn test_user_provided_code() {
    let source = r#"
# ==============================================================================
# Web RARS Complex Feature Test Suite
# Tests: Recursion, Memory Access (lw/sw), Stack Frames, Branching, ecall Syscalls
# ==============================================================================

.data
    prompt_fib:     .string "--- Task 1: Recursive Fibonacci ---\nFibonacci("
    prompt_equals:  .string ") = "
    newline:        .string "\n"
    
    prompt_array:   .string "\n--- Task 2: Array In-Place Bubble Sort ---\nOriginal Array: "
    prompt_sorted:  .string "Sorted Array:   "
    space:          .string " "
    
    # Test Array for Sorting
    array_len:      .word 8
    test_array:     .word 64, 34, 25, 12, 22, 11, 90, 5

.text
.globl main

# ------------------------------------------------------------------------------
# MAIN ENTRY POINT
# ------------------------------------------------------------------------------
main:
    # --- TASK 1: RUN RECURSIVE FIBONACCI ---
    # Print Fibonacci Prompt
    la a0, prompt_fib
    li a7, 4                # Syscall 4: Print String
    ecall

    li a0, 10               # Compute Fib(10)
    li a7, 1                # Syscall 1: Print Int
    ecall

    la a0, prompt_equals
    li a7, 4
    ecall

    li a0, 10               # Argument n = 10
    jal ra, fibonacci       # Call fibonacci(10)

    # Print Result
    mv a0, a1               # Return value stored in a1
    li a7, 1
    ecall

    la a0, newline
    li a7, 4
    ecall

    # --- TASK 2: SORT ARRAY ---
    # Print Original Array Header
    la a0, prompt_array
    li a7, 4
    ecall

    la a0, test_array
    lw a1, array_len
    jal ra, print_array

    # Call Bubble Sort
    la a0, test_array
    lw a1, array_len
    jal ra, bubble_sort

    # Print Sorted Array Header
    la a0, prompt_sorted
    li a7, 4
    ecall

    la a0, test_array
    lw a1, array_len
    jal ra, print_array

    # --- EXIT PROGRAM ---
    li a7, 10               # Syscall 10: Exit
    ecall


# ------------------------------------------------------------------------------
# FUNCTION: fibonacci(n: a0) -> a1
# Recursive implementation testing stack preservation
# ------------------------------------------------------------------------------
fibonacci:
    # Prologue: Allocate stack space (16-byte aligned)
    addi sp, sp, -16
    sw ra, 12(sp)
    sw s0, 8(sp)
    sw s1, 4(sp)

    mv s0, a0               # s0 = n

    # Base Cases: n == 0 or n == 1
    li t0, 2
    blt s0, t0, fib_base

    # Recursive Step: fib(n-1) + fib(n-2)
    addi a0, s0, -1
    jal ra, fibonacci
    mv s1, a1               # s1 = fib(n-1)

    addi a0, s0, -2
    jal ra, fibonacci       # a1 = fib(n-2)

    add a1, s1, a1          # Return fib(n-1) + fib(n-2)
    j fib_epilogue

fib_base:
    mv a1, s0               # Return n

fib_epilogue:
    # Epilogue: Restore stack
    lw s1, 4(sp)
    lw s0, 8(sp)
    lw ra, 12(sp)
    addi sp, sp, 16
    ret


# ------------------------------------------------------------------------------
# FUNCTION: bubble_sort(arr: a0, len: a1)
# Tests nested loops, conditional branching, and pointer loads/stores
# ------------------------------------------------------------------------------
bubble_sort:
    addi t0, zero, 0        # i = 0
outer_loop:
    bge t0, a1, sort_done   # Exit when i >= len
    
    addi t1, zero, 0        # j = 0
    sub t2, a1, t0          # limit = len - i - 1
    addi t2, t2, -1

inner_loop:
    bge t1, t2, next_outer  # Exit inner loop when j >= limit

    # Calculate memory addresses: arr[j] and arr[j+1]
    slli t3, t1, 2          # Offset j * 4
    add t4, a0, t3          # Address of arr[j]
    
    lw t5, 0(t4)            # t5 = arr[j]
    lw t6, 4(t4)            # t6 = arr[j+1]

    # Compare and Swap if arr[j] > arr[j+1]
    ble t5, t6, no_swap
    sw t6, 0(t4)            # arr[j] = t6
    sw t5, 4(t4)            # arr[j+1] = t5

no_swap:
    addi t1, t1, 1          # j++
    j inner_loop

next_outer:
    addi t0, t0, 1          # i++
    j outer_loop

sort_done:
    ret


# ------------------------------------------------------------------------------
# HELPER: print_array(arr: a0, len: a1)
# ------------------------------------------------------------------------------
print_array:
    addi sp, sp, -16
    sw ra, 12(sp)
    sw s0, 8(sp)
    sw s1, 4(sp)

    mv s0, a0               # s0 = base pointer
    mv s1, a1               # s1 = length
    li t0, 0                # Index counter

print_loop:
    bge t0, s1, print_end

    # Load element
    slli t1, t0, 2
    add t2, s0, t1
    lw a0, 0(t2)
    
    # Save index around syscall
    addi sp, sp, -4
    sw t0, 0(sp)

    li a7, 1                # Print element
    ecall

    la a0, space
    li a7, 4                # Print space
    ecall

    lw t0, 0(sp)
    addi sp, sp, 4

    addi t0, t0, 1
    j print_loop

print_end:
    la a0, newline
    li a7, 4
    ecall

    lw s1, 4(sp)
    lw s0, 8(sp)
    lw ra, 12(sp)
    addi sp, sp, 16
    ret
"#;
    let res = assemble(source);
    assert!(res.is_ok(), "Assembly failed");
    let program = res.unwrap();
    let mut cpu = RiscvCpu::new();
    cpu.load_program(&program);
    let mut steps = 0;
    while !cpu.is_halted && steps < 50_000 {
        cpu.step();
        steps += 1;
    }
    println!("Steps executed: {}, PC: {}, Halted: {}", steps, cpu.get_pc(), cpu.is_halted);
    assert!(
        cpu.is_halted,
        "Program should finish executing via exit ecall"
    );
}
