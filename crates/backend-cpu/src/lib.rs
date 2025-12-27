//! # Backend CPU
//! 
//! Ejecución nativa x86-64 con optimizaciones SIMD.
//! Licencia: Apache-2.0 (extraíble del core GPL)

use zom_core::{
    ExecutionBackend, BackendCapabilities, BackendError,
    Cost, Job, JobResult, JobType,
};

/// Backend CPU nativo
pub struct CpuBackend {
    /// Nombre del CPU
    cpu_name: String,
    /// Número de cores
    cores: u32,
    /// Soporta AVX2
    has_avx2: bool,
    /// Soporta AVX-512
    has_avx512: bool,
}

impl CpuBackend {
    /// Crea un nuevo backend CPU con detección automática
    pub fn new() -> Self {
        Self {
            cpu_name: Self::detect_cpu_name(),
            cores: std::thread::available_parallelism()
                .map(|p| p.get() as u32)
                .unwrap_or(1),
            has_avx2: Self::detect_avx2(),
            has_avx512: Self::detect_avx512(),
        }
    }
    
    fn detect_cpu_name() -> String {
        #[cfg(target_os = "windows")]
        {
            std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "Unknown CPU".to_string())
        }
        #[cfg(not(target_os = "windows"))]
        {
            "Unknown CPU".to_string()
        }
    }
    
    fn detect_avx2() -> bool {
        #[cfg(target_arch = "x86_64")]
        {
            is_x86_feature_detected!("avx2")
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            false
        }
    }
    
    fn detect_avx512() -> bool {
        #[cfg(target_arch = "x86_64")]
        {
            is_x86_feature_detected!("avx512f")
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            false
        }
    }
    
    /// Genera código x86-64 para VectorAdd
    fn compile_vector_add(&self, size: usize) -> Vec<u8> {
        // Código x86-64 optimizado con SIMD
        let mut code = Vec::new();
        
        // Prologue
        code.extend_from_slice(&[0x55]); // push rbp
        code.extend_from_slice(&[0x48, 0x89, 0xE5]); // mov rbp, rsp
        
        // Loop con SIMD (simplificado)
        code.extend_from_slice(&[0x31, 0xC9]); // xor ecx, ecx
        
        if self.has_avx2 {
            // Usar AVX2: procesar 8 floats a la vez
            code.extend_from_slice(&[
                0xC5, 0xFC, 0x28, 0x04, 0x8F, // vmovaps ymm0, [rdi + rcx*4]
                0xC5, 0xFC, 0x58, 0x04, 0x8E, // vaddps ymm0, ymm0, [rsi + rcx*4]
                0xC5, 0xFC, 0x29, 0x04, 0x8A, // vmovaps [rdx + rcx*4], ymm0
            ]);
        } else {
            // SSE: procesar 4 floats a la vez
            code.extend_from_slice(&[
                0x0F, 0x28, 0x04, 0x8F, // movaps xmm0, [rdi + rcx*4]
                0x0F, 0x58, 0x04, 0x8E, // addps xmm0, [rsi + rcx*4]
                0x0F, 0x29, 0x04, 0x8A, // movaps [rdx + rcx*4], xmm0
            ]);
        }
        
        // Epilogue
        code.extend_from_slice(&[0x5D]); // pop rbp
        code.extend_from_slice(&[0xC3]); // ret
        
        // Metadata: tamaño
        code.extend_from_slice(&(size as u32).to_le_bytes());
        
        code
    }
    
    /// Genera código x86-64 para MatMul
    fn compile_matmul(&self, m: usize, n: usize, k: usize) -> Vec<u8> {
        let mut code = Vec::new();
        
        // Prologue
        code.extend_from_slice(&[0x55, 0x48, 0x89, 0xE5]);
        
        // Loop tiling (simplificado)
        code.extend_from_slice(&[0x31, 0xC0]); // xor eax, eax
        
        // Epilogue
        code.extend_from_slice(&[0x5D, 0xC3]);
        
        // Metadata
        code.extend_from_slice(&(m as u32).to_le_bytes());
        code.extend_from_slice(&(n as u32).to_le_bytes());
        code.extend_from_slice(&(k as u32).to_le_bytes());
        
        code
    }
}

impl Default for CpuBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl ExecutionBackend for CpuBackend {
    fn name(&self) -> &'static str {
        "CPU"
    }
    
    fn is_available(&self) -> bool {
        true // CPU siempre disponible
    }
    
    fn capabilities(&self) -> BackendCapabilities {
        BackendCapabilities {
            device_name: self.cpu_name.clone(),
            memory_total: 0, // No aplica para CPU
            memory_free: 0,
            compute_units: self.cores,
            max_clock_mhz: 0,
            memory_bandwidth_gbps: 50.0, // DDR4 típico
            supports_fp16: false,
            supports_fp64: true,
            supports_tensor_cores: false,
        }
    }
    
    fn estimate_cost(&self, job: &Job) -> Cost {
        let flops = job.estimated_flops();
        // Estimación: ~10 GFLOPS por core para operaciones vectoriales
        let gflops = (self.cores as f64) * 10.0;
        let time_us = (flops as f64 / (gflops * 1_000_000_000.0)) * 1_000_000.0;
        
        Cost::cpu(time_us, flops)
    }
    
    fn compile(&self, job: &Job) -> Result<Vec<u8>, BackendError> {
        let code = match &job.job_type {
            JobType::VectorAdd { size } => self.compile_vector_add(*size),
            JobType::MatMul { m, n, k } => self.compile_matmul(*m, *n, *k),
            JobType::Saxpy { size, .. } => self.compile_vector_add(*size), // Similar a VectorAdd
            JobType::Reduction { size } => self.compile_vector_add(*size), // Simplificado
            _ => {
                return Err(BackendError::CompilationError(
                    "Tipo de trabajo no soportado".to_string()
                ));
            }
        };
        
        Ok(code)
    }
    
    fn execute(&self, _binary: &[u8], job: &Job) -> Result<JobResult, BackendError> {
        // En producción, esto ejecutaría el código binario
        // Por ahora, simulamos la ejecución
        let cost = self.estimate_cost(job);
        
        Ok(JobResult::success("CPU", cost.time_us))
    }
    
    fn priority(&self) -> i32 {
        0 // Prioridad base
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_cpu_backend_available() {
        let backend = CpuBackend::new();
        assert!(backend.is_available());
        assert_eq!(backend.name(), "CPU");
    }
    
    #[test]
    fn test_compile_vector_add() {
        let backend = CpuBackend::new();
        let job = Job::vector_add(1000);
        let binary = backend.compile(&job).unwrap();
        assert!(!binary.is_empty());
    }
}
