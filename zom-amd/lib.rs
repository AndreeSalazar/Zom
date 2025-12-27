//! # Zom-AMD
//! 
//! Integración ADead-BIB + ROCm para compilación directa a binario/HEX.
//! 
//! ## Características
//! - Compilación directa a binario nativo x86-64 (HIP-CPU)
//! - Compilación a bytecode AMD GCN/RDNA (HIP-GPU)
//! - Generación de HEX para debug y análisis
//! - Fallback automático CPU cuando no hay GPU AMD
//! 
//! ## Uso Básico
//! ```rust
//! use zom_amd::{AmdCodegen, CodegenBuilder};
//! 
//! // Crear codegen con detección automática
//! let codegen = AmdCodegen::new();
//! 
//! // O usar builder para configuración específica
//! let codegen = CodegenBuilder::new()
//!     .cpu_mode()
//!     .opt_level(3)
//!     .emit_hex(true)
//!     .build();
//! 
//! // Compilar código ADead-BIB
//! let result = codegen.compile_source(r#"
//!     fn main() {
//!         println("Hello from Zom-AMD!");
//!     }
//! "#)?;
//! ```
//! 
//! ## Licencias
//! - ADead-BIB Core: GPLv2
//! - Zom-AMD: Apache 2.0
//! - HIP-CPU (AMD): MIT

pub mod core;
pub mod codegen;
pub mod hip_cpu;
pub mod hip_gpu;
pub mod runtime;
pub mod optimizer;
pub mod benchmark;

// Re-exports principales
pub use core::{ZomAmdCompiler, ZomAmdConfig, AmdMode, CompileResult};
pub use codegen::{AmdCodegen, CodegenBuilder, CompileStats};
pub use hip_cpu::{HipCpuRuntime, Dim3, ThreadContext};
pub use hip_gpu::HipGpuRuntime;
pub use runtime::{ZomAmdRuntime, ExecutionResult, DeviceInfo};

/// Versión de Zom-AMD
pub const VERSION: &str = "0.1.0";

/// Detecta el modo AMD disponible
pub fn detect_mode() -> AmdMode {
    let gpu = HipGpuRuntime::new();
    if gpu.is_available() {
        AmdMode::HipGpu
    } else {
        AmdMode::HipCpu
    }
}

/// Información del sistema AMD
pub fn system_info() -> String {
    let mode = detect_mode();
    let runtime = ZomAmdRuntime::new();
    let info = runtime.device_info();
    
    format!(
        "Zom-AMD v{}\n\
         Mode: {:?}\n\
         Device: {}\n\
         Compute Units: {}\n\
         Memory: {} MB\n\
         Architecture: {}",
        VERSION,
        mode,
        info.name,
        info.compute_units,
        info.memory / (1024 * 1024),
        info.arch
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_version() {
        assert_eq!(VERSION, "0.1.0");
    }
    
    #[test]
    fn test_detect_mode() {
        let mode = detect_mode();
        // Sin GPU AMD, debe ser HipCpu
        assert_eq!(mode, AmdMode::HipCpu);
    }
    
    #[test]
    fn test_system_info() {
        let info = system_info();
        assert!(info.contains("Zom-AMD"));
        assert!(info.contains("Mode:"));
    }
}
