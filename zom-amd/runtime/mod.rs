//! # Zom-AMD Runtime
//! 
//! Runtime unificado que selecciona automáticamente entre HIP-CPU y HIP-GPU.
//! 
//! ## Uso
//! ```rust
//! let runtime = ZomAmdRuntime::new();
//! runtime.execute(binary)?;
//! ```

use super::hip_cpu::HipCpuRuntime;
use super::hip_gpu::HipGpuRuntime;
use super::core::AmdMode;

/// Runtime unificado Zom-AMD
pub struct ZomAmdRuntime {
    /// Modo activo
    mode: AmdMode,
    /// Runtime CPU
    cpu: HipCpuRuntime,
    /// Runtime GPU
    gpu: HipGpuRuntime,
}

impl ZomAmdRuntime {
    /// Crea runtime con detección automática
    pub fn new() -> Self {
        let gpu = HipGpuRuntime::new();
        let cpu = HipCpuRuntime::new();
        
        let mode = if gpu.is_available() {
            AmdMode::HipGpu
        } else {
            AmdMode::HipCpu
        };
        
        Self { mode, cpu, gpu }
    }
    
    /// Crea runtime forzando modo CPU
    pub fn cpu_only() -> Self {
        Self {
            mode: AmdMode::HipCpu,
            cpu: HipCpuRuntime::new(),
            gpu: HipGpuRuntime::new(),
        }
    }
    
    /// Crea runtime forzando modo GPU
    pub fn gpu_only() -> Result<Self, String> {
        let gpu = HipGpuRuntime::new();
        if !gpu.is_available() {
            return Err("GPU AMD no disponible".to_string());
        }
        
        Ok(Self {
            mode: AmdMode::HipGpu,
            cpu: HipCpuRuntime::new(),
            gpu,
        })
    }
    
    /// Modo activo
    pub fn mode(&self) -> AmdMode {
        self.mode
    }
    
    /// Información del dispositivo activo
    pub fn device_info(&self) -> DeviceInfo {
        match self.mode {
            AmdMode::HipCpu => {
                let info = self.cpu.device_info();
                DeviceInfo {
                    name: info.name,
                    mode: "HIP-CPU".to_string(),
                    compute_units: info.compute_units,
                    memory: info.total_memory as u64,
                    arch: "x86-64".to_string(),
                }
            }
            AmdMode::HipGpu => {
                let info = self.gpu.device_info();
                DeviceInfo {
                    name: info.name,
                    mode: "HIP-GPU".to_string(),
                    compute_units: info.compute_units,
                    memory: info.vram_total,
                    arch: info.gfx_arch,
                }
            }
            AmdMode::Auto => unreachable!(),
        }
    }
    
    /// Ejecuta binario Zom-AMD
    pub fn execute(&self, binary: &[u8]) -> Result<ExecutionResult, String> {
        // Verificar magic
        if binary.len() < 4 {
            return Err("Binario demasiado corto".to_string());
        }
        
        let magic = &binary[0..4];
        
        match magic {
            b"ZOMC" => self.execute_cpu(binary),
            b"ZOMG" => self.execute_gpu(binary),
            _ => {
                // Intentar como PE/ELF nativo
                if &binary[0..2] == b"MZ" || &binary[0..4] == &[0x7F, b'E', b'L', b'F'] {
                    self.execute_native(binary)
                } else {
                    Err("Formato de binario no reconocido".to_string())
                }
            }
        }
    }
    
    fn execute_cpu(&self, binary: &[u8]) -> Result<ExecutionResult, String> {
        let start = std::time::Instant::now();
        
        // Parsear bytecode ZOMC
        // TODO: Implementar ejecución real
        
        let elapsed = start.elapsed();
        
        Ok(ExecutionResult {
            success: true,
            mode_used: AmdMode::HipCpu,
            execution_time_us: elapsed.as_micros() as u64,
            output: None,
            error: None,
        })
    }
    
    fn execute_gpu(&self, binary: &[u8]) -> Result<ExecutionResult, String> {
        if !self.gpu.is_available() {
            // Fallback a CPU
            return self.execute_cpu(binary);
        }
        
        let start = std::time::Instant::now();
        
        // TODO: Implementar ejecución GPU real
        
        let elapsed = start.elapsed();
        
        Ok(ExecutionResult {
            success: true,
            mode_used: AmdMode::HipGpu,
            execution_time_us: elapsed.as_micros() as u64,
            output: None,
            error: None,
        })
    }
    
    fn execute_native(&self, binary: &[u8]) -> Result<ExecutionResult, String> {
        // Escribir a archivo temporal y ejecutar
        let temp_path = std::env::temp_dir().join("zom_temp.exe");
        
        std::fs::write(&temp_path, binary)
            .map_err(|e| format!("Error escribiendo temporal: {}", e))?;
        
        #[cfg(target_os = "windows")]
        {
            // En Windows, ejecutar directamente
            let start = std::time::Instant::now();
            
            let output = std::process::Command::new(&temp_path)
                .output()
                .map_err(|e| format!("Error ejecutando: {}", e))?;
            
            let elapsed = start.elapsed();
            
            // Limpiar
            let _ = std::fs::remove_file(&temp_path);
            
            Ok(ExecutionResult {
                success: output.status.success(),
                mode_used: self.mode,
                execution_time_us: elapsed.as_micros() as u64,
                output: Some(String::from_utf8_lossy(&output.stdout).to_string()),
                error: if output.status.success() {
                    None
                } else {
                    Some(String::from_utf8_lossy(&output.stderr).to_string())
                },
            })
        }
        
        #[cfg(not(target_os = "windows"))]
        {
            // En Linux, dar permisos de ejecución
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&temp_path)
                .map_err(|e| format!("Error obteniendo metadata: {}", e))?
                .permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&temp_path, perms)
                .map_err(|e| format!("Error estableciendo permisos: {}", e))?;
            
            let start = std::time::Instant::now();
            
            let output = std::process::Command::new(&temp_path)
                .output()
                .map_err(|e| format!("Error ejecutando: {}", e))?;
            
            let elapsed = start.elapsed();
            
            // Limpiar
            let _ = std::fs::remove_file(&temp_path);
            
            Ok(ExecutionResult {
                success: output.status.success(),
                mode_used: self.mode,
                execution_time_us: elapsed.as_micros() as u64,
                output: Some(String::from_utf8_lossy(&output.stdout).to_string()),
                error: if output.status.success() {
                    None
                } else {
                    Some(String::from_utf8_lossy(&output.stderr).to_string())
                },
            })
        }
    }
}

impl Default for ZomAmdRuntime {
    fn default() -> Self {
        Self::new()
    }
}

/// Información del dispositivo
#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub name: String,
    pub mode: String,
    pub compute_units: u32,
    pub memory: u64,
    pub arch: String,
}

/// Resultado de ejecución
#[derive(Debug)]
pub struct ExecutionResult {
    pub success: bool,
    pub mode_used: AmdMode,
    pub execution_time_us: u64,
    pub output: Option<String>,
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_runtime_creation() {
        let runtime = ZomAmdRuntime::new();
        // Sin GPU AMD, debe usar CPU
        assert_eq!(runtime.mode(), AmdMode::HipCpu);
    }
    
    #[test]
    fn test_device_info() {
        let runtime = ZomAmdRuntime::new();
        let info = runtime.device_info();
        
        assert!(!info.name.is_empty());
        assert!(info.compute_units > 0);
    }
    
    #[test]
    fn test_cpu_only() {
        let runtime = ZomAmdRuntime::cpu_only();
        assert_eq!(runtime.mode(), AmdMode::HipCpu);
    }
}
