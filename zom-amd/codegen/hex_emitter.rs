//! # HEX Emitter
//! 
//! Genera representaciones HEX para debug y análisis de binarios AMD.

/// Formato de salida HEX
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HexFormat {
    /// Formato estándar (offset + hex + ascii)
    Standard,
    /// Solo bytes hex
    Raw,
    /// Formato Intel HEX
    IntelHex,
    /// Formato con anotaciones AMD
    Annotated,
}

/// Emite binario en formato HEX
pub fn emit_hex(binary: &[u8], format: HexFormat) -> String {
    match format {
        HexFormat::Standard => emit_standard(binary),
        HexFormat::Raw => emit_raw(binary),
        HexFormat::IntelHex => emit_intel_hex(binary),
        HexFormat::Annotated => emit_annotated(binary),
    }
}

/// Formato estándar: offset + hex + ascii
fn emit_standard(binary: &[u8]) -> String {
    let mut output = String::new();
    
    output.push_str("; Zom-AMD HEX Dump\n");
    output.push_str(&format!("; Size: {} bytes ({:#X})\n\n", binary.len(), binary.len()));
    
    for (i, chunk) in binary.chunks(16).enumerate() {
        // Offset
        output.push_str(&format!("{:08X}  ", i * 16));
        
        // Hex bytes
        for (j, byte) in chunk.iter().enumerate() {
            output.push_str(&format!("{:02X} ", byte));
            if j == 7 {
                output.push(' ');
            }
        }
        
        // Padding
        for j in chunk.len()..16 {
            output.push_str("   ");
            if j == 7 {
                output.push(' ');
            }
        }
        
        // ASCII
        output.push_str(" |");
        for byte in chunk {
            if *byte >= 0x20 && *byte < 0x7F {
                output.push(*byte as char);
            } else {
                output.push('.');
            }
        }
        output.push_str("|\n");
    }
    
    output
}

/// Solo bytes hex sin formato
fn emit_raw(binary: &[u8]) -> String {
    binary.iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Formato Intel HEX (para programadores)
fn emit_intel_hex(binary: &[u8]) -> String {
    let mut output = String::new();
    let mut address = 0u16;
    
    for chunk in binary.chunks(16) {
        let len = chunk.len() as u8;
        let addr_hi = (address >> 8) as u8;
        let addr_lo = (address & 0xFF) as u8;
        
        // Calcular checksum
        let mut checksum: u8 = len;
        checksum = checksum.wrapping_add(addr_hi);
        checksum = checksum.wrapping_add(addr_lo);
        checksum = checksum.wrapping_add(0x00); // Record type: data
        
        for byte in chunk {
            checksum = checksum.wrapping_add(*byte);
        }
        checksum = (!checksum).wrapping_add(1);
        
        // Emitir línea
        output.push(':');
        output.push_str(&format!("{:02X}", len));
        output.push_str(&format!("{:04X}", address));
        output.push_str("00"); // Record type: data
        
        for byte in chunk {
            output.push_str(&format!("{:02X}", byte));
        }
        
        output.push_str(&format!("{:02X}\n", checksum));
        
        address += 16;
    }
    
    // End of file record
    output.push_str(":00000001FF\n");
    
    output
}

/// Formato con anotaciones AMD
fn emit_annotated(binary: &[u8]) -> String {
    let mut output = String::new();
    
    output.push_str("; ============================================\n");
    output.push_str("; Zom-AMD Annotated HEX Dump\n");
    output.push_str("; ============================================\n\n");
    
    let mut offset = 0;
    
    // Detectar y anotar secciones conocidas
    if binary.len() >= 4 {
        // Verificar headers conocidos
        if &binary[0..2] == b"MZ" {
            output.push_str("; [PE Header Detected]\n");
            annotate_pe_header(&mut output, binary);
        } else if &binary[0..4] == &[0x7F, b'E', b'L', b'F'] {
            output.push_str("; [ELF Header Detected]\n");
            annotate_elf_header(&mut output, binary);
        } else if &binary[0..4] == b"ZOMC" {
            output.push_str("; [Zom-AMD CPU Bytecode]\n");
            annotate_zom_cpu(&mut output, binary);
        } else if &binary[0..4] == b"ZOMG" {
            output.push_str("; [Zom-AMD GPU Bytecode]\n");
            annotate_zom_gpu(&mut output, binary);
        }
    }
    
    output.push_str("\n; Raw HEX:\n");
    output.push_str(&emit_standard(binary));
    
    output
}

fn annotate_pe_header(output: &mut String, binary: &[u8]) {
    output.push_str(&format!("; DOS Magic: {:02X} {:02X} (MZ)\n", binary[0], binary[1]));
    
    if binary.len() >= 0x40 {
        let e_lfanew = u32::from_le_bytes([binary[0x3C], binary[0x3D], binary[0x3E], binary[0x3F]]);
        output.push_str(&format!("; PE Header Offset: {:#X}\n", e_lfanew));
        
        if binary.len() > e_lfanew as usize + 4 {
            let pe_offset = e_lfanew as usize;
            if &binary[pe_offset..pe_offset+4] == b"PE\0\0" {
                output.push_str("; PE Signature: Valid\n");
                
                if binary.len() > pe_offset + 6 {
                    let machine = u16::from_le_bytes([binary[pe_offset+4], binary[pe_offset+5]]);
                    let machine_str = match machine {
                        0x8664 => "x86-64",
                        0x014C => "i386",
                        0xAA64 => "ARM64",
                        _ => "Unknown",
                    };
                    output.push_str(&format!("; Machine: {:#X} ({})\n", machine, machine_str));
                }
            }
        }
    }
}

fn annotate_elf_header(output: &mut String, binary: &[u8]) {
    output.push_str("; ELF Magic: 7F 45 4C 46\n");
    
    if binary.len() >= 16 {
        let class = match binary[4] {
            1 => "32-bit",
            2 => "64-bit",
            _ => "Unknown",
        };
        let endian = match binary[5] {
            1 => "Little Endian",
            2 => "Big Endian",
            _ => "Unknown",
        };
        let osabi = match binary[7] {
            0x00 => "System V",
            0x03 => "Linux",
            0x40 => "AMD GPU HSA",
            _ => "Other",
        };
        
        output.push_str(&format!("; Class: {}\n", class));
        output.push_str(&format!("; Endian: {}\n", endian));
        output.push_str(&format!("; OS/ABI: {}\n", osabi));
    }
}

fn annotate_zom_cpu(output: &mut String, binary: &[u8]) {
    output.push_str("; Magic: ZOMC (Zom CPU)\n");
    
    if binary.len() >= 8 {
        let version = u16::from_le_bytes([binary[4], binary[5]]);
        output.push_str(&format!("; Version: {}.{}\n", version >> 8, version & 0xFF));
        output.push_str("; Target: x86-64 (HIP-CPU)\n");
    }
}

fn annotate_zom_gpu(output: &mut String, binary: &[u8]) {
    output.push_str("; Magic: ZOMG (Zom GPU)\n");
    
    if binary.len() >= 8 {
        let version = u16::from_le_bytes([binary[4], binary[5]]);
        let arch = binary[6];
        
        let arch_str = match arch {
            0x09 => "gfx900 (Vega)",
            0x10 => "gfx1010 (RDNA1)",
            0x13 => "gfx1030 (RDNA2)",
            0x14 => "gfx1100 (RDNA3)",
            _ => "Unknown",
        };
        
        output.push_str(&format!("; Version: {}.{}\n", version >> 8, version & 0xFF));
        output.push_str(&format!("; Architecture: {}\n", arch_str));
    }
}

/// Convierte HEX string a bytes
pub fn hex_to_bytes(hex: &str) -> Result<Vec<u8>, String> {
    let hex = hex.replace(" ", "").replace("\n", "").replace("\r", "");
    
    if hex.len() % 2 != 0 {
        return Err("HEX string debe tener longitud par".to_string());
    }
    
    let mut bytes = Vec::new();
    for i in (0..hex.len()).step_by(2) {
        let byte = u8::from_str_radix(&hex[i..i+2], 16)
            .map_err(|e| format!("Error parseando HEX: {}", e))?;
        bytes.push(byte);
    }
    
    Ok(bytes)
}

/// Convierte bytes a HEX string compacto
pub fn bytes_to_hex(bytes: &[u8]) -> String {
    bytes.iter()
        .map(|b| format!("{:02X}", b))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_emit_standard() {
        let data = vec![0x4D, 0x5A, 0x90, 0x00];
        let hex = emit_hex(&data, HexFormat::Standard);
        
        assert!(hex.contains("4D 5A 90 00"));
        assert!(hex.contains("MZ"));
    }
    
    #[test]
    fn test_emit_raw() {
        let data = vec![0xAB, 0xCD, 0xEF];
        let hex = emit_hex(&data, HexFormat::Raw);
        
        assert_eq!(hex, "AB CD EF");
    }
    
    #[test]
    fn test_intel_hex() {
        let data = vec![0x00, 0x01, 0x02, 0x03];
        let hex = emit_hex(&data, HexFormat::IntelHex);
        
        assert!(hex.starts_with(':'));
        assert!(hex.contains(":00000001FF")); // EOF record
    }
    
    #[test]
    fn test_hex_roundtrip() {
        let original = vec![0xDE, 0xAD, 0xBE, 0xEF];
        let hex = bytes_to_hex(&original);
        let back = hex_to_bytes(&hex).unwrap();
        
        assert_eq!(original, back);
    }
}
