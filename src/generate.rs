use crate::ir;

struct Generator {
    data: Vec<u8>,
    data_indexes: Vec<(usize, usize)>,
}

impl Generator {
    fn new() -> Self {
        Self {
            data: Vec::new(),
            data_indexes: Vec::new(),
        }
    }
    fn generate(&mut self, ir: &[ir::Instruction]) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(b"\x7fELF"); // magic
        buf.extend_from_slice(b"\x02\x01\x01\x03\x00"); // 64-bit, little endian, ELF version 1, GNU/Linux, ABI version 0
        buf.extend_from_slice(b"\x00\x00\x00\x00\x00\x00\x00"); // Padding
        buf.extend_from_slice(b"\x02\x00\x3e\x00\x01\x00\x00\x00"); // Executable file, AMD x86-64, ELD version 1
        buf.extend_from_slice(b"\x78\x00\x40\x00\x00\x00\x00\x00"); // Entry point (hardcoded)
        buf.extend_from_slice(b"\x40\x00\x00\x00\x00\x00\x00\x00"); // Program header table offset
        buf.extend_from_slice(b"\x00\x00\x00\x00\x00\x00\x00\x00"); // Section header table offset
        buf.extend_from_slice(b"\x00\x00\x00\x00"); // Flags
        buf.extend_from_slice(b"\x40\x00\x38\x00"); // Header size, Program header table entry size
        buf.extend_from_slice(b"\x01\x00\x40\x00"); // Program header table entry count, Section header table entry count
        buf.extend_from_slice(b"\x00\x00\x00\x00"); // Section header table entry size

        buf.extend_from_slice(b"\x01\x00\x00\x00\x07\x00\x00\x00"); // Loadable RWX segment
        buf.extend_from_slice(b"\x00\x00\x00\x00\x00\x00\x00\x00"); // Segment offset
        buf.extend_from_slice(b"\x00\x00\x40\x00\x00\x00\x00\x00"); // Segment virtual address
        buf.extend_from_slice(b"\x00\x00\x40\x00\x00\x00\x00\x00"); // Segment physical address

        let size_index = buf.len();
        buf.extend_from_slice(b"\x00\x00\x00\x00\x00\x00\x00\x00"); // Size on disk
        buf.extend_from_slice(b"\x00\x00\x00\x00\x00\x00\x00\x00"); // Size in memory

        buf.extend_from_slice(b"\x00\x10\x00\x00\x00\x00\x00\x00"); // Flags

        let mut code = Vec::new();
        for instruction in ir {
            self.generate_instruction(&mut code, instruction);
        }

        let file_size = buf.len() + code.len() + self.data.len();
        buf[size_index..size_index + 8].copy_from_slice(&file_size.to_le_bytes());
        buf[size_index + 8..size_index + 16].copy_from_slice(&file_size.to_le_bytes());

        let data_index = buf.len() + code.len();
        for &(offset, data_offset) in &self.data_indexes {
            code[offset..offset + 4].copy_from_slice(
                &(0x00400000 + data_index as u32 + data_offset as u32).to_le_bytes(),
            );
        }

        buf.extend_from_slice(&code);
        buf.extend_from_slice(&self.data);

        buf
    }

    fn generate_instruction(&mut self, buf: &mut Vec<u8>, ir: &ir::Instruction) {
        match ir {
            ir::Instruction::Ret => {
                // mov rax, 60
                buf.extend_from_slice(&asm::MOV_R64_I32);
                buf.extend_from_slice(&asm::MOV_RAX);
                buf.extend_from_slice(&60u32.to_le_bytes());
                // xor rdi, rdi
                buf.extend_from_slice(&asm::XOR_RM64_R64);
                buf.extend_from_slice(&asm::XOR_RDI);
                // syscall
                buf.extend_from_slice(&asm::SYSCALL);
            }
            ir::Instruction::Write(file, string) => {
                let fileno: u32 = match file {
                    ir::File::Stdin => 0,
                    ir::File::Stdout => 1,
                    ir::File::Stderr => 2,
                };
                // mov rax, 1
                buf.extend_from_slice(&asm::MOV_R64_I32);
                buf.extend_from_slice(&asm::MOV_RAX);
                buf.extend_from_slice(&1u32.to_le_bytes());
                // mov rdi, <fileno>
                buf.extend_from_slice(&asm::MOV_R64_I32);
                buf.extend_from_slice(&asm::MOV_RDI);
                buf.extend_from_slice(&fileno.to_le_bytes());
                // mov rsi, <address>
                buf.extend_from_slice(&asm::MOV_R64_I32);
                buf.extend_from_slice(&asm::MOV_RSI);
                self.data_indexes.push((buf.len(), self.data.len()));
                self.data.extend_from_slice(string.as_bytes());
                buf.extend_from_slice(&[0; 4]);
                // mov rdx, <length>
                if string.len() > u32::MAX as usize {
                    todo!("64-bit");
                } else {
                    let length = string.len() as u32;
                    buf.extend_from_slice(&asm::MOV_R64_I32);
                    buf.extend_from_slice(&asm::MOV_RDX);
                    buf.extend_from_slice(&length.to_le_bytes());
                }
                // syscall
                buf.extend_from_slice(&asm::SYSCALL);
            }
        }
    }
}

pub fn generate(ir: &[ir::Instruction]) -> Vec<u8> {
    let mut generator = Generator::new();
    generator.generate(ir)
}

#[allow(unused)]
mod asm {
    pub const SYSCALL: [u8; 2] = [0x0f, 0x05];

    pub const XOR_RM64_R64: [u8; 2] = [0x48, 0x31];
    pub const XOR_RAX: [u8; 1] = [0xc0];
    pub const XOR_RCX: [u8; 1] = [0xc9];
    pub const XOR_RDX: [u8; 1] = [0xd2];
    pub const XOR_RBX: [u8; 1] = [0xdb];
    pub const XOR_RSP: [u8; 1] = [0xe4];
    pub const XOR_RBP: [u8; 1] = [0xed];
    pub const XOR_RSI: [u8; 1] = [0xf6];
    pub const XOR_RDI: [u8; 1] = [0xff];

    pub const MOV_R64_I32: [u8; 2] = [0x48, 0xc7];
    pub const MOV_RAX: [u8; 1] = [0xc0];
    pub const MOV_RCX: [u8; 1] = [0xc1];
    pub const MOV_RDX: [u8; 1] = [0xc2];
    pub const MOV_RBX: [u8; 1] = [0xc3];
    pub const MOV_RSP: [u8; 1] = [0xc4];
    pub const MOV_RBP: [u8; 1] = [0xc5];
    pub const MOV_RSI: [u8; 1] = [0xc6];
    pub const MOV_RDI: [u8; 1] = [0xc7];
}
