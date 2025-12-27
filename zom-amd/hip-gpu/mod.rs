//! # HIP-GPU Runtime
//! 
//! Capa de ejecución HIP para GPU AMD (ROCm).
//! Requiere GPU AMD compatible (RX 6000/7000, Instinct MI).
//! 
//! ## Características
//! - Ejecución nativa en GPU AMD
//! - Integración con ROCm runtime
//! - Máximo rendimiento

use std::process::Command;

/// Runtime HIP para GPU AMD
pub struct HipGpuRuntime {
    /// ¿GPU disponible?
    available: bool,
    /// Nombre del dispositivo
    device_name: String,
    /// Arquitectura GFX
    gfx_arch: String,
    /// VRAM total en bytes
    vram_total: u64,
    /// Compute Units
    compute_units: u32,
}

impl HipGpuRuntime {
    /// Crea nuevo runtime HIP-GPU con detección automática
    pub fn new() -> Self {
        let mut runtime = Self {
            available: false,
            device_name: String::new(),
            gfx_arch: String::new(),
            vram_total: 0,
            compute_units: 0,
        };
        runtime.detect();
        runtime
    }
    
    /// Detecta GPU AMD
    fn detect(&mut self) {
        // Intentar rocm-smi
        if let Ok(output) = Command::new("rocm-smi")
            .args(["--showproductname"])
            .output()
        {
            if output.status.success() {
                self.available = true;
                self.parse_rocm_info(&String::from_utf8_lossy(&output.stdout));
                return;
            }
        }
        
        // Intentar hipinfo
        if let Ok(output) = Command::new("hipinfo").output() {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                if stdout.contains("AMD") || stdout.contains("gfx") {
                    self.available = true;
                    self.parse_hip_info(&stdout);
                    return;
                }
            }
        }
        
        self.available = false;
    }
    
    fn parse_rocm_info(&mut self, output: &str) {
        for line in output.lines() {
            if line.contains("Card series") || line.contains("GPU") {
                self.device_name = line.split(':').last()
                    .unwrap_or("AMD GPU")
                    .trim()
                    .to_string();
            }
        }
        self.estimate_specs();
    }
    
    fn parse_hip_info(&mut self, output: &str) {
        for line in output.lines() {
            if line.contains("Name:") {
                self.device_name = line.split(':').last()
                    .unwrap_or("AMD GPU")
                    .trim()
                    .to_string();
            }
            if line.contains("gcnArch") || line.contains("gfx") {
                if let Some(arch) = line.split_whitespace().find(|s| s.starts_with("gfx")) {
                    self.gfx_arch = arch.to_string();
                }
            }
        }
        self.estimate_specs();
    }
    
    fn estimate_specs(&mut self) {
        // Estimar specs basado en nombre/arquitectura
        if self.device_name.contains("7900 XTX") {
            self.compute_units = 96;
            self.vram_total = 24 * 1024 * 1024 * 1024;
            self.gfx_arch = "gfx1100".to_string();
        } else if self.device_name.contains("7900 XT") {
            self.compute_units = 84;
            self.vram_total = 20 * 1024 * 1024 * 1024;
            self.gfx_arch = "gfx1100".to_string();
        } else if self.device_name.contains("6900 XT") {
            self.compute_units = 80;
            self.vram_total = 16 * 1024 * 1024 * 1024;
            self.gfx_arch = "gfx1030".to_string();
        } else if self.device_name.contains("6800 XT") {
            self.compute_units = 72;
            self.vram_total = 16 * 1024 * 1024 * 1024;
            self.gfx_arch = "gfx1030".to_string();
        } else if self.device_name.contains("6700 XT") {
            self.compute_units = 40;
            self.vram_total = 12 * 1024 * 1024 * 1024;
            self.gfx_arch = "gfx1031".to_string();
        } else {
            self.compute_units = 32;
            self.vram_total = 8 * 1024 * 1024 * 1024;
            self.gfx_arch = "gfx900".to_string();
        }
    }
    
    /// ¿Está disponible la GPU?
    pub fn is_available(&self) -> bool {
        self.available
    }
    
    /// Nombre del dispositivo
    pub fn device_name(&self) -> &str {
        &self.device_name
    }
    
    /// Arquitectura GFX
    pub fn gfx_arch(&self) -> &str {
        &self.gfx_arch
    }
    
    /// VRAM total
    pub fn vram_total(&self) -> u64 {
        self.vram_total
    }
    
    /// Compute Units
    pub fn compute_units(&self) -> u32 {
        self.compute_units
    }
    
    /// Compila código HIP con hipcc
    pub fn compile_hip(&self, source: &str, output_path: &str) -> Result<(), String> {
        if !self.available {
            return Err("GPU AMD no disponible".to_string());
        }
        
        // Escribir source a archivo temporal
        let temp_path = format!("{}.hip", output_path);
        std::fs::write(&temp_path, source)
            .map_err(|e| format!("Error escribiendo source: {}", e))?;
        
        // Compilar con hipcc
        let output = Command::new("hipcc")
            .args([
                "-O3",
                &format!("--offload-arch={}", self.gfx_arch),
                "-o", output_path,
                &temp_path,
            ])
            .output()
            .map_err(|e| format!("Error ejecutando hipcc: {}", e))?;
        
        // Limpiar temporal
        let _ = std::fs::remove_file(&temp_path);
        
        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }
    
    /// Ejecuta binario compilado
    pub fn execute(&self, binary_path: &str) -> Result<String, String> {
        if !self.available {
            return Err("GPU AMD no disponible".to_string());
        }
        
        let output = Command::new(binary_path)
            .output()
            .map_err(|e| format!("Error ejecutando: {}", e))?;
        
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }
}

impl Default for HipGpuRuntime {
    fn default() -> Self {
        Self::new()
    }
}

/// Información detallada del dispositivo GPU
#[derive(Debug)]
pub struct GpuDeviceInfo {
    pub name: String,
    pub gfx_arch: String,
    pub compute_units: u32,
    pub vram_total: u64,
    pub max_threads_per_block: u32,
    pub max_shared_memory: usize,
    pub clock_mhz: u32,
    pub memory_bandwidth_gbps: f64,
}

impl HipGpuRuntime {
    /// Obtiene información detallada del dispositivo
    pub fn device_info(&self) -> GpuDeviceInfo {
        let (clock, bandwidth) = match self.gfx_arch.as_str() {
            "gfx1100" => (2500, 960.0),  // RDNA3
            "gfx1030" => (2250, 512.0),  // RDNA2
            "gfx1010" => (1905, 448.0),  // RDNA1
            "gfx900" => (1630, 484.0),   // Vega
            _ => (1500, 256.0),
        };
        
        GpuDeviceInfo {
            name: self.device_name.clone(),
            gfx_arch: self.gfx_arch.clone(),
            compute_units: self.compute_units,
            vram_total: self.vram_total,
            max_threads_per_block: 1024,
            max_shared_memory: 64 * 1024,
            clock_mhz: clock,
            memory_bandwidth_gbps: bandwidth,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_runtime_creation() {
        let runtime = HipGpuRuntime::new();
        // En sistema sin GPU AMD, debe estar no disponible
        // En sistema con GPU AMD, debe estar disponible
        println!("GPU Available: {}", runtime.is_available());
        println!("Device: {}", runtime.device_name());
    }
    
    #[test]
    fn test_device_info() {
        let runtime = HipGpuRuntime::new();
        let info = runtime.device_info();
        println!("{:?}", info);
    }
}
