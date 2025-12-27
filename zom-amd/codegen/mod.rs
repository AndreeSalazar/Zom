//! # Zom-AMD Codegen
//! 
//! Generación de código binario/HEX directo para AMD.
//! Integra ADead-BIB IR con backends HIP-CPU y HIP-GPU.
//! 
//! ## Flujo de Compilación
//! ```
//! ADead-BIB Source (.adB)
//!        ↓
//!    Parser/AST
//!        ↓
//!    ADead-BIB IR
//!        ↓
//!    Zom-AMD Codegen  ←── Este módulo
//!        ↓
//! ┌──────┴──────┐
//! │             │
//! HIP-CPU      HIP-GPU
//! (x86-64)     (GCN/RDNA)
//!        ↓
//!    Binario Nativo + HEX
//! ```

pub mod amd_opcodes;
pub mod hex_emitter;

use super::core::{ZomAmdCompiler, ZomAmdConfig, AmdMode, CompileResult};
use std::path::Path;

/// Generador de código AMD
pub struct AmdCodegen {
    compiler: ZomAmdCompiler,
}

impl AmdCodegen {
    /// Crea nuevo codegen con configuración por defecto
    pub fn new() -> Self {
        Self {
            compiler: ZomAmdCompiler::default(),
        }
    }
    
    /// Crea codegen con configuración específica
    pub fn with_config(config: ZomAmdConfig) -> Self {
        Self {
            compiler: ZomAmdCompiler::new(config),
        }
    }
    
    /// Modo de ejecución detectado
    pub fn mode(&self) -> AmdMode {
        self.compiler.mode()
    }
    
    /// Compila archivo .adB a binario AMD
    pub fn compile_file(&self, input: &Path, output: &Path) -> Result<CompileStats, String> {
        let result = self.compiler.compile_file(input)?;
        
        // Escribir binario
        std::fs::write(output, &result.binary)
            .map_err(|e| format!("Error escribiendo binario: {}", e))?;
        
        // Escribir HEX si disponible
        if let Some(hex) = &result.hex {
            let hex_path = output.with_extension("hex");
            std::fs::write(&hex_path, hex)
                .map_err(|e| format!("Error escribiendo HEX: {}", e))?;
        }
        
        // Escribir código HIP si disponible
        if let Some(hip) = &result.hip_code {
            let hip_path = output.with_extension("hip");
            std::fs::write(&hip_path, hip)
                .map_err(|e| format!("Error escribiendo HIP: {}", e))?;
        }
        
        Ok(CompileStats {
            binary_size: result.stats.binary_size,
            hex_generated: result.hex.is_some(),
            hip_generated: result.hip_code.is_some(),
            mode: self.mode(),
            compile_time_ms: result.stats.compile_time_ms,
        })
    }
    
    /// Compila código fuente directamente
    pub fn compile_source(&self, source: &str) -> Result<CompileResult, String> {
        // Parsear a IR
        let ir = self.parse_adead_bib(source)?;
        
        // Compilar IR
        self.compiler.compile_ir(&ir)
    }
    
    /// Parsea código ADead-BIB a IR
    fn parse_adead_bib(&self, source: &str) -> Result<Vec<u8>, String> {
        // TODO: Integrar con parser real de ADead-BIB
        // Por ahora, generar IR de prueba
        
        let mut ir = Vec::new();
        
        // Magic: ADEAD0
        ir.extend_from_slice(&[0xAD, 0xEA, 0xD0, 0x00]);
        
        // Versión
        ir.extend_from_slice(&[0x01, 0x00]);
        
        // Analizar source básico
        if source.contains("fn main") {
            // Marcar que tiene función main
            ir.push(0x01);
        } else {
            ir.push(0x00);
        }
        
        // Contar líneas de código
        let lines = source.lines().count();
        ir.extend_from_slice(&(lines as u16).to_le_bytes());
        
        Ok(ir)
    }
}

impl Default for AmdCodegen {
    fn default() -> Self {
        Self::new()
    }
}

/// Estadísticas de compilación
#[derive(Debug)]
pub struct CompileStats {
    pub binary_size: usize,
    pub hex_generated: bool,
    pub hip_generated: bool,
    pub mode: AmdMode,
    pub compile_time_ms: u64,
}

/// Builder para configuración de codegen
pub struct CodegenBuilder {
    config: ZomAmdConfig,
}

impl CodegenBuilder {
    pub fn new() -> Self {
        Self {
            config: ZomAmdConfig::default(),
        }
    }
    
    /// Forzar modo HIP-CPU
    pub fn cpu_mode(mut self) -> Self {
        self.config.mode = AmdMode::HipCpu;
        self
    }
    
    /// Forzar modo HIP-GPU
    pub fn gpu_mode(mut self) -> Self {
        self.config.mode = AmdMode::HipGpu;
        self
    }
    
    /// Establecer arquitectura objetivo
    pub fn target_arch(mut self, arch: &str) -> Self {
        self.config.target_arch = arch.to_string();
        self
    }
    
    /// Nivel de optimización (0-3)
    pub fn opt_level(mut self, level: u8) -> Self {
        self.config.opt_level = level.min(3);
        self
    }
    
    /// Emitir HEX
    pub fn emit_hex(mut self, emit: bool) -> Self {
        self.config.emit_hex = emit;
        self
    }
    
    /// Emitir código HIP intermedio
    pub fn emit_hip(mut self, emit: bool) -> Self {
        self.config.emit_hip = emit;
        self
    }
    
    /// Construir codegen
    pub fn build(self) -> AmdCodegen {
        AmdCodegen::with_config(self.config)
    }
}

impl Default for CodegenBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_codegen_creation() {
        let codegen = AmdCodegen::new();
        // Sin GPU AMD, debe ser HipCpu
        assert_eq!(codegen.mode(), AmdMode::HipCpu);
    }
    
    #[test]
    fn test_builder() {
        let codegen = CodegenBuilder::new()
            .cpu_mode()
            .opt_level(3)
            .emit_hex(true)
            .emit_hip(true)
            .build();
        
        assert_eq!(codegen.mode(), AmdMode::HipCpu);
    }
    
    #[test]
    fn test_compile_source() {
        let codegen = AmdCodegen::new();
        let source = r#"
fn main() {
    println("Hello from Zom-AMD!");
}
"#;
        
        let result = codegen.compile_source(source);
        assert!(result.is_ok());
        
        let compiled = result.unwrap();
        assert!(!compiled.binary.is_empty());
        assert!(compiled.hex.is_some());
    }
}
