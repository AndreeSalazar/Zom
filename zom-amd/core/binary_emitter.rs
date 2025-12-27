//! # Binary Emitter
//! 
//! Emite binarios nativos (.exe/.elf) y HEX desde bytecode HIP.
//! 
//! ## Formatos de Salida
//! - **Windows**: PE64 ejecutable
//! - **Linux**: ELF64 ejecutable
//! - **HEX**: Representación hexadecimal para debug/análisis

use super::hip_compiler::{HipBytecode, CompileMode};
use super::ZomAmdConfig;

/// Emite binario nativo desde bytecode HIP
pub fn emit(bytecode: &HipBytecode, config: &ZomAmdConfig) -> Result<Vec<u8>, String> {
    match bytecode.mode {
        CompileMode::Cpu => emit_cpu_binary(bytecode, config),
        CompileMode::Gpu => emit_gpu_binary(bytecode, config),
    }
}

/// Emite binario para CPU (PE64 en Windows, ELF64 en Linux)
fn emit_cpu_binary(bytecode: &HipBytecode, _config: &ZomAmdConfig) -> Result<Vec<u8>, String> {
    let mut binary = Vec::new();
    
    #[cfg(target_os = "windows")]
    {
        // Generar PE64 mínimo
        binary = emit_pe64(bytecode)?;
    }
    
    #[cfg(not(target_os = "windows"))]
    {
        // Generar ELF64
        binary = emit_elf64(bytecode)?;
    }
    
    // Fallback: Si no hay target específico, generar PE64
    if binary.is_empty() {
        binary = emit_pe64(bytecode)?;
    }
    
    Ok(binary)
}

/// Emite binario para GPU AMD (HSA Code Object)
fn emit_gpu_binary(bytecode: &HipBytecode, config: &ZomAmdConfig) -> Result<Vec<u8>, String> {
    let mut binary = Vec::new();
    
    // AMD HSA Code Object header (simplificado)
    // En realidad es un ELF con secciones específicas AMD
    
    // ELF Magic
    binary.extend_from_slice(&[0x7F, b'E', b'L', b'F']);
    
    // ELF64, little endian, version 1
    binary.extend_from_slice(&[0x02, 0x01, 0x01, 0x40]); // 0x40 = ELFOSABI_AMDGPU_HSA
    
    // Padding
    binary.extend_from_slice(&[0x00; 8]);
    
    // e_type: ET_DYN (shared object - code object)
    binary.extend_from_slice(&[0x03, 0x00]);
    
    // e_machine: EM_AMDGPU
    binary.extend_from_slice(&[0xE0, 0x00]); // 224 = EM_AMDGPU
    
    // e_version
    binary.extend_from_slice(&[0x01, 0x00, 0x00, 0x00]);
    
    // e_entry (entry point)
    binary.extend_from_slice(&[0x00; 8]);
    
    // e_phoff (program header offset)
    binary.extend_from_slice(&0x40u64.to_le_bytes());
    
    // e_shoff (section header offset) - después del código
    let code_start = 0x100usize;
    let code_size = bytecode.code.len();
    let shoff = code_start + code_size;
    binary.extend_from_slice(&(shoff as u64).to_le_bytes());
    
    // e_flags - arquitectura AMD
    let flags = match config.target_arch.as_str() {
        "gfx900" => 0x2C,  // gfx900
        "gfx1010" => 0x33, // gfx1010
        "gfx1030" => 0x36, // gfx1030
        "gfx1100" => 0x41, // gfx1100
        _ => 0x36,
    };
    binary.extend_from_slice(&(flags as u32).to_le_bytes());
    
    // e_ehsize
    binary.extend_from_slice(&0x40u16.to_le_bytes());
    
    // e_phentsize, e_phnum
    binary.extend_from_slice(&0x38u16.to_le_bytes());
    binary.extend_from_slice(&0x01u16.to_le_bytes());
    
    // e_shentsize, e_shnum, e_shstrndx
    binary.extend_from_slice(&0x40u16.to_le_bytes());
    binary.extend_from_slice(&0x03u16.to_le_bytes());
    binary.extend_from_slice(&0x02u16.to_le_bytes());
    
    // Program header (PT_LOAD)
    // p_type
    binary.extend_from_slice(&0x01u32.to_le_bytes()); // PT_LOAD
    // p_flags
    binary.extend_from_slice(&0x05u32.to_le_bytes()); // PF_R | PF_X
    // p_offset
    binary.extend_from_slice(&(code_start as u64).to_le_bytes());
    // p_vaddr
    binary.extend_from_slice(&0x00u64.to_le_bytes());
    // p_paddr
    binary.extend_from_slice(&0x00u64.to_le_bytes());
    // p_filesz
    binary.extend_from_slice(&(code_size as u64).to_le_bytes());
    // p_memsz
    binary.extend_from_slice(&(code_size as u64).to_le_bytes());
    // p_align
    binary.extend_from_slice(&0x1000u64.to_le_bytes());
    
    // Padding hasta code_start
    while binary.len() < code_start {
        binary.push(0x00);
    }
    
    // Código del kernel
    binary.extend_from_slice(&bytecode.code);
    
    // Section headers (simplificado)
    // .text section
    binary.extend_from_slice(&[0x00; 0x40]); // NULL section
    
    // .text
    binary.extend_from_slice(&0x01u32.to_le_bytes()); // sh_name
    binary.extend_from_slice(&0x01u32.to_le_bytes()); // SHT_PROGBITS
    binary.extend_from_slice(&0x06u64.to_le_bytes()); // SHF_ALLOC | SHF_EXECINSTR
    binary.extend_from_slice(&0x00u64.to_le_bytes()); // sh_addr
    binary.extend_from_slice(&(code_start as u64).to_le_bytes()); // sh_offset
    binary.extend_from_slice(&(code_size as u64).to_le_bytes()); // sh_size
    binary.extend_from_slice(&[0x00; 24]); // resto
    
    Ok(binary)
}

/// Genera PE64 mínimo para Windows
fn emit_pe64(bytecode: &HipBytecode) -> Result<Vec<u8>, String> {
    let mut pe = Vec::new();
    
    let code = &bytecode.code;
    let code_size = code.len();
    
    // Alinear código a 512 bytes
    let aligned_code_size = (code_size + 511) & !511;
    
    // === DOS Header (64 bytes) ===
    pe.extend_from_slice(&[0x4D, 0x5A]); // "MZ"
    pe.extend_from_slice(&[0x90; 58]); // DOS stub padding
    pe.extend_from_slice(&[0x80, 0x00, 0x00, 0x00]); // e_lfanew = 0x80
    
    // DOS stub (hasta 0x80)
    while pe.len() < 0x80 {
        pe.push(0x00);
    }
    
    // === PE Signature ===
    pe.extend_from_slice(b"PE\0\0");
    
    // === COFF Header (20 bytes) ===
    pe.extend_from_slice(&0x8664u16.to_le_bytes()); // Machine: x64
    pe.extend_from_slice(&0x01u16.to_le_bytes());   // NumberOfSections
    pe.extend_from_slice(&0x00u32.to_le_bytes());   // TimeDateStamp
    pe.extend_from_slice(&0x00u32.to_le_bytes());   // PointerToSymbolTable
    pe.extend_from_slice(&0x00u32.to_le_bytes());   // NumberOfSymbols
    pe.extend_from_slice(&0xF0u16.to_le_bytes());   // SizeOfOptionalHeader
    pe.extend_from_slice(&0x22u16.to_le_bytes());   // Characteristics: EXECUTABLE_IMAGE | LARGE_ADDRESS_AWARE
    
    // === Optional Header PE32+ (240 bytes) ===
    pe.extend_from_slice(&0x020Bu16.to_le_bytes()); // Magic: PE32+
    pe.extend_from_slice(&[0x01, 0x00]);            // Linker version
    pe.extend_from_slice(&(aligned_code_size as u32).to_le_bytes()); // SizeOfCode
    pe.extend_from_slice(&0x00u32.to_le_bytes());   // SizeOfInitializedData
    pe.extend_from_slice(&0x00u32.to_le_bytes());   // SizeOfUninitializedData
    pe.extend_from_slice(&0x1000u32.to_le_bytes()); // AddressOfEntryPoint
    pe.extend_from_slice(&0x1000u32.to_le_bytes()); // BaseOfCode
    
    // ImageBase
    pe.extend_from_slice(&0x140000000u64.to_le_bytes());
    
    // SectionAlignment, FileAlignment
    pe.extend_from_slice(&0x1000u32.to_le_bytes());
    pe.extend_from_slice(&0x200u32.to_le_bytes());
    
    // OS Version
    pe.extend_from_slice(&0x06u16.to_le_bytes()); // MajorOSVersion
    pe.extend_from_slice(&0x00u16.to_le_bytes()); // MinorOSVersion
    pe.extend_from_slice(&0x00u16.to_le_bytes()); // MajorImageVersion
    pe.extend_from_slice(&0x00u16.to_le_bytes()); // MinorImageVersion
    pe.extend_from_slice(&0x06u16.to_le_bytes()); // MajorSubsystemVersion
    pe.extend_from_slice(&0x00u16.to_le_bytes()); // MinorSubsystemVersion
    pe.extend_from_slice(&0x00u32.to_le_bytes()); // Win32VersionValue
    
    // SizeOfImage (headers + code section aligned)
    let size_of_image = 0x2000u32 + (aligned_code_size as u32);
    pe.extend_from_slice(&size_of_image.to_le_bytes());
    
    // SizeOfHeaders
    pe.extend_from_slice(&0x200u32.to_le_bytes());
    
    // Checksum
    pe.extend_from_slice(&0x00u32.to_le_bytes());
    
    // Subsystem: CONSOLE
    pe.extend_from_slice(&0x03u16.to_le_bytes());
    
    // DllCharacteristics: NX_COMPAT | DYNAMIC_BASE | HIGH_ENTROPY_VA
    pe.extend_from_slice(&0x8160u16.to_le_bytes());
    
    // Stack/Heap sizes
    pe.extend_from_slice(&0x100000u64.to_le_bytes()); // SizeOfStackReserve
    pe.extend_from_slice(&0x1000u64.to_le_bytes());   // SizeOfStackCommit
    pe.extend_from_slice(&0x100000u64.to_le_bytes()); // SizeOfHeapReserve
    pe.extend_from_slice(&0x1000u64.to_le_bytes());   // SizeOfHeapCommit
    
    // LoaderFlags
    pe.extend_from_slice(&0x00u32.to_le_bytes());
    
    // NumberOfRvaAndSizes
    pe.extend_from_slice(&0x10u32.to_le_bytes());
    
    // Data directories (16 entries, all zero for minimal PE)
    for _ in 0..16 {
        pe.extend_from_slice(&0x00u64.to_le_bytes());
    }
    
    // === Section Header: .text ===
    pe.extend_from_slice(b".text\0\0\0");           // Name
    pe.extend_from_slice(&(code_size as u32).to_le_bytes()); // VirtualSize
    pe.extend_from_slice(&0x1000u32.to_le_bytes()); // VirtualAddress
    pe.extend_from_slice(&(aligned_code_size as u32).to_le_bytes()); // SizeOfRawData
    pe.extend_from_slice(&0x200u32.to_le_bytes());  // PointerToRawData
    pe.extend_from_slice(&0x00u32.to_le_bytes());   // PointerToRelocations
    pe.extend_from_slice(&0x00u32.to_le_bytes());   // PointerToLinenumbers
    pe.extend_from_slice(&0x00u16.to_le_bytes());   // NumberOfRelocations
    pe.extend_from_slice(&0x00u16.to_le_bytes());   // NumberOfLinenumbers
    pe.extend_from_slice(&0x60000020u32.to_le_bytes()); // Characteristics: CODE | EXECUTE | READ
    
    // Padding hasta 0x200
    while pe.len() < 0x200 {
        pe.push(0x00);
    }
    
    // === Code Section ===
    pe.extend_from_slice(code);
    
    // Padding hasta aligned_code_size
    while pe.len() < 0x200 + aligned_code_size {
        pe.push(0x00);
    }
    
    Ok(pe)
}

/// Genera ELF64 para Linux
#[allow(dead_code)]
fn emit_elf64(bytecode: &HipBytecode) -> Result<Vec<u8>, String> {
    let mut elf = Vec::new();
    
    let code = &bytecode.code;
    let code_size = code.len();
    
    // ELF Header
    elf.extend_from_slice(&[0x7F, b'E', b'L', b'F']); // Magic
    elf.push(0x02); // 64-bit
    elf.push(0x01); // Little endian
    elf.push(0x01); // ELF version
    elf.push(0x00); // System V ABI
    elf.extend_from_slice(&[0x00; 8]); // Padding
    
    elf.extend_from_slice(&0x02u16.to_le_bytes()); // e_type: ET_EXEC
    elf.extend_from_slice(&0x3Eu16.to_le_bytes()); // e_machine: x86-64
    elf.extend_from_slice(&0x01u32.to_le_bytes()); // e_version
    
    let entry_point = 0x401000u64;
    elf.extend_from_slice(&entry_point.to_le_bytes()); // e_entry
    
    elf.extend_from_slice(&0x40u64.to_le_bytes()); // e_phoff
    elf.extend_from_slice(&0x00u64.to_le_bytes()); // e_shoff (no sections)
    
    elf.extend_from_slice(&0x00u32.to_le_bytes()); // e_flags
    elf.extend_from_slice(&0x40u16.to_le_bytes()); // e_ehsize
    elf.extend_from_slice(&0x38u16.to_le_bytes()); // e_phentsize
    elf.extend_from_slice(&0x01u16.to_le_bytes()); // e_phnum
    elf.extend_from_slice(&0x40u16.to_le_bytes()); // e_shentsize
    elf.extend_from_slice(&0x00u16.to_le_bytes()); // e_shnum
    elf.extend_from_slice(&0x00u16.to_le_bytes()); // e_shstrndx
    
    // Program Header (PT_LOAD)
    elf.extend_from_slice(&0x01u32.to_le_bytes()); // p_type: PT_LOAD
    elf.extend_from_slice(&0x05u32.to_le_bytes()); // p_flags: PF_R | PF_X
    elf.extend_from_slice(&0x00u64.to_le_bytes()); // p_offset
    elf.extend_from_slice(&0x400000u64.to_le_bytes()); // p_vaddr
    elf.extend_from_slice(&0x400000u64.to_le_bytes()); // p_paddr
    
    let file_size = 0x78 + code_size;
    elf.extend_from_slice(&(file_size as u64).to_le_bytes()); // p_filesz
    elf.extend_from_slice(&(file_size as u64).to_le_bytes()); // p_memsz
    elf.extend_from_slice(&0x1000u64.to_le_bytes()); // p_align
    
    // Code
    elf.extend_from_slice(code);
    
    Ok(elf)
}

/// Convierte binario a representación HEX
pub fn to_hex(binary: &[u8]) -> String {
    let mut hex = String::new();
    
    hex.push_str("; Zom-AMD Binary HEX Dump\n");
    hex.push_str(&format!("; Size: {} bytes\n\n", binary.len()));
    
    for (i, chunk) in binary.chunks(16).enumerate() {
        // Offset
        hex.push_str(&format!("{:08X}  ", i * 16));
        
        // Hex bytes
        for (j, byte) in chunk.iter().enumerate() {
            hex.push_str(&format!("{:02X} ", byte));
            if j == 7 {
                hex.push(' ');
            }
        }
        
        // Padding si chunk incompleto
        for j in chunk.len()..16 {
            hex.push_str("   ");
            if j == 7 {
                hex.push(' ');
            }
        }
        
        // ASCII
        hex.push(' ');
        for byte in chunk {
            if *byte >= 0x20 && *byte < 0x7F {
                hex.push(*byte as char);
            } else {
                hex.push('.');
            }
        }
        
        hex.push('\n');
    }
    
    hex
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zom_amd::core::hip_compiler;
    use crate::zom_amd::core::ir_to_hip;
    
    #[test]
    fn test_emit_pe64() {
        let ir_bytes = vec![0xAD, 0xEA, 0xD0, 0x00];
        let hip_ir = ir_to_hip::convert(&ir_bytes).unwrap();
        let config = ZomAmdConfig::default();
        let bytecode = hip_compiler::compile_cpu(&hip_ir, &config).unwrap();
        
        let binary = emit_pe64(&bytecode).unwrap();
        
        // Verificar MZ header
        assert_eq!(&binary[0..2], &[0x4D, 0x5A]);
        // Verificar PE signature
        assert_eq!(&binary[0x80..0x84], b"PE\0\0");
    }
    
    #[test]
    fn test_to_hex() {
        let binary = vec![0x4D, 0x5A, 0x90, 0x00, 0x03, 0x00, 0x00, 0x00];
        let hex = to_hex(&binary);
        
        assert!(hex.contains("4D 5A 90 00"));
        assert!(hex.contains("MZ"));
    }
}
