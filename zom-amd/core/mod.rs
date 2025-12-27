//! # Zom-AMD Core
//! 
//! Integración ADead-BIB + HIP para compilación directa a binario/HEX.
//! 
//! ## Arquitectura
//! ```
//! ADead-BIB IR → Zom-AMD Core → HIP Bytecode → Binario Nativo
//! ```
//! 
//! ## Licencia: Apache-2.0

pub mod ir_to_hip;
pub mod hip_compiler;
pub mod binary_emitter;

use std::path::Path;

/// Modo de ejecución AMD
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmdMode {
    /// HIP-CPU: Ejecución en CPU (Ryzen 5 5600X)
    HipCpu,
    /// HIP-GPU: Ejecución en GPU AMD (RX 6000/7000)
    HipGpu,
    /// Auto: Detecta automáticamente
    Auto,
}

impl Default for AmdMode {
    fn default() -> Self {
        AmdMode::Auto
    }
}

/// Configuración de compilación Zom-AMD
#[derive(Debug, Clone)]
pub struct ZomAmdConfig {
    /// Modo de ejecución
    pub mode: AmdMode,
    /// Arquitectura objetivo (gfx1030, gfx1100, etc.)
    pub target_arch: String,
    /// Optimización nivel (0-3)
    pub opt_level: u8,
    /// Generar HEX además de binario
    pub emit_hex: bool,
    /// Generar código HIP intermedio
    pub emit_hip: bool,
    /// Path a HIP-CPU headers
    pub hip_cpu_path: Option<String>,
}

impl Default for ZomAmdConfig {
    fn default() -> Self {
        Self {
            mode: AmdMode::Auto,
            target_arch: "gfx1030".to_string(), // RDNA2 default
            opt_level: 2,
            emit_hex: true,
            emit_hip: false,
            hip_cpu_path: None,
        }
    }
}

/// Resultado de compilación
#[derive(Debug)]
pub struct CompileResult {
    /// Binario nativo generado
    pub binary: Vec<u8>,
    /// Código HEX (si emit_hex = true)
    pub hex: Option<String>,
    /// Código HIP intermedio (si emit_hip = true)
    pub hip_code: Option<String>,
    /// Estadísticas
    pub stats: CompileStats,
}

/// Estadísticas de compilación
#[derive(Debug, Default)]
pub struct CompileStats {
    /// Tamaño binario en bytes
    pub binary_size: usize,
    /// Número de kernels generados
    pub kernel_count: usize,
    /// Registros usados por kernel
    pub registers_per_kernel: usize,
    /// Memoria compartida por kernel
    pub shared_mem_per_kernel: usize,
    /// Tiempo de compilación en ms
    pub compile_time_ms: u64,
}

/// Compilador principal Zom-AMD
pub struct ZomAmdCompiler {
    config: ZomAmdConfig,
    detected_mode: AmdMode,
}

impl ZomAmdCompiler {
    /// Crea nuevo compilador con configuración
    pub fn new(config: ZomAmdConfig) -> Self {
        let detected_mode = Self::detect_mode(&config);
        Self {
            config,
            detected_mode,
        }
    }
    
    /// Detecta el modo de ejecución disponible
    fn detect_mode(config: &ZomAmdConfig) -> AmdMode {
        if config.mode != AmdMode::Auto {
            return config.mode;
        }
        
        // Intentar detectar GPU AMD
        if Self::has_amd_gpu() {
            AmdMode::HipGpu
        } else {
            // Fallback a HIP-CPU (Ryzen 5 5600X)
            AmdMode::HipCpu
        }
    }
    
    /// Verifica si hay GPU AMD disponible
    fn has_amd_gpu() -> bool {
        // Intentar rocm-smi
        if let Ok(output) = std::process::Command::new("rocm-smi")
            .arg("--showproductname")
            .output()
        {
            if output.status.success() {
                return true;
            }
        }
        
        // Intentar hipinfo
        if let Ok(output) = std::process::Command::new("hipinfo").output() {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                return stdout.contains("AMD") || stdout.contains("Radeon");
            }
        }
        
        false
    }
    
    /// Obtiene el modo detectado
    pub fn mode(&self) -> AmdMode {
        self.detected_mode
    }
    
    /// Compila IR de ADead-BIB a binario AMD
    pub fn compile_ir(&self, ir: &[u8]) -> Result<CompileResult, String> {
        let start = std::time::Instant::now();
        
        // 1. Convertir IR a representación HIP
        let hip_ir = ir_to_hip::convert(ir)?;
        
        // 2. Compilar a bytecode según modo
        let bytecode = match self.detected_mode {
            AmdMode::HipCpu => hip_compiler::compile_cpu(&hip_ir, &self.config)?,
            AmdMode::HipGpu => hip_compiler::compile_gpu(&hip_ir, &self.config)?,
            AmdMode::Auto => unreachable!(), // Ya resuelto en detect_mode
        };
        
        // 3. Emitir binario nativo
        let binary = binary_emitter::emit(&bytecode, &self.config)?;
        
        // 4. Generar HEX si solicitado
        let hex = if self.config.emit_hex {
            Some(binary_emitter::to_hex(&binary))
        } else {
            None
        };
        
        // 5. Código HIP intermedio si solicitado
        let hip_code = if self.config.emit_hip {
            Some(hip_ir.to_hip_source())
        } else {
            None
        };
        
        let compile_time = start.elapsed().as_millis() as u64;
        
        Ok(CompileResult {
            binary: binary.clone(),
            hex,
            hip_code,
            stats: CompileStats {
                binary_size: binary.len(),
                kernel_count: hip_ir.kernel_count(),
                registers_per_kernel: 32, // Estimado
                shared_mem_per_kernel: 0,
                compile_time_ms: compile_time,
            },
        })
    }
    
    /// Compila archivo .adB a binario AMD
    pub fn compile_file(&self, path: &Path) -> Result<CompileResult, String> {
        let source = std::fs::read_to_string(path)
            .map_err(|e| format!("Error leyendo archivo: {}", e))?;
        
        // Usar parser de ADead-BIB
        // TODO: Integrar con adead_bib::parse()
        let ir = self.parse_to_ir(&source)?;
        
        self.compile_ir(&ir)
    }
    
    /// Parsea código ADead-BIB a IR
    fn parse_to_ir(&self, _source: &str) -> Result<Vec<u8>, String> {
        // TODO: Integrar con parser ADead-BIB existente
        // Por ahora retorna IR placeholder
        Ok(vec![0xAD, 0xEA, 0xD0, 0x00]) // Magic: ADEAD0
    }
}

impl Default for ZomAmdCompiler {
    fn default() -> Self {
        Self::new(ZomAmdConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_default_config() {
        let config = ZomAmdConfig::default();
        assert_eq!(config.opt_level, 2);
        assert!(config.emit_hex);
    }
    
    #[test]
    fn test_compiler_creation() {
        let compiler = ZomAmdCompiler::default();
        // Sin GPU AMD, debe ser HipCpu
        assert_eq!(compiler.mode(), AmdMode::HipCpu);
    }
}
