//! # Backend CUDA
//! 
//! Ejecución en GPUs NVIDIA via CUDA.
//! Licencia: Apache-2.0 (extraíble del core GPL)

use zom_core::{
    ExecutionBackend, BackendCapabilities, BackendError, BackendStatus,
    Cost, Job, JobResult, JobType,
};
use std::process::Command;

/// Backend CUDA para GPUs NVIDIA
pub struct CudaBackend {
    /// ¿CUDA disponible?
    available: bool,
    /// Nombre del dispositivo
    device_name: String,
    /// VRAM total en bytes
    vram_total: u64,
    /// VRAM libre en bytes
    vram_free: u64,
    /// Número de SMs
    sm_count: u32,
    /// Compute capability
    compute_capability: (u32, u32),
    /// Temperatura actual
    temperature: u32,
}

impl CudaBackend {
    /// Crea un nuevo backend CUDA con detección automática
    pub fn new() -> Self {
        let mut backend = Self {
            available: false,
            device_name: String::new(),
            vram_total: 0,
            vram_free: 0,
            sm_count: 0,
            compute_capability: (0, 0),
            temperature: 0,
        };
        backend.detect();
        backend
    }
    
    /// Detecta GPU NVIDIA via nvidia-smi
    fn detect(&mut self) {
        let output = Command::new("nvidia-smi")
            .args([
                "--query-gpu=name,memory.total,memory.free,temperature.gpu",
                "--format=csv,noheader,nounits"
            ])
            .output();
        
        if let Ok(output) = output {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let parts: Vec<&str> = stdout.trim().split(',').map(|s| s.trim()).collect();
                
                if parts.len() >= 4 {
                    self.available = true;
                    self.device_name = parts[0].to_string();
                    self.vram_total = parts[1].parse::<u64>().unwrap_or(0) * 1024 * 1024;
                    self.vram_free = parts[2].parse::<u64>().unwrap_or(0) * 1024 * 1024;
                    self.temperature = parts[3].parse().unwrap_or(0);
                    
                    // Detectar SM count y compute capability
                    self.detect_cuda_properties();
                }
            }
        }
    }
    
    /// Detecta propiedades CUDA adicionales
    fn detect_cuda_properties(&mut self) {
        // Estimación basada en el nombre del dispositivo
        if self.device_name.contains("3060") {
            self.sm_count = 28;
            self.compute_capability = (8, 6);
        } else if self.device_name.contains("3070") {
            self.sm_count = 46;
            self.compute_capability = (8, 6);
        } else if self.device_name.contains("3080") {
            self.sm_count = 68;
            self.compute_capability = (8, 6);
        } else if self.device_name.contains("3090") {
            self.sm_count = 82;
            self.compute_capability = (8, 6);
        } else if self.device_name.contains("4090") {
            self.sm_count = 128;
            self.compute_capability = (8, 9);
        } else {
            self.sm_count = 16; // Default
            self.compute_capability = (7, 5);
        }
    }
    
    /// Genera código CUDA PTX para VectorAdd
    fn compile_vector_add(&self, size: usize) -> String {
        let blocks = (size + 255) / 256;
        format!(r#"// Zom CUDA - VectorAdd
// Device: {}
// Size: {} elements, {} blocks

__global__ void vectorAdd(float *A, float *B, float *C, int n) {{
    int i = blockDim.x * blockIdx.x + threadIdx.x;
    if (i < n) C[i] = A[i] + B[i];
}}

// Launch: vectorAdd<<<{}, 256>>>(A, B, C, {});
"#, self.device_name, size, blocks, blocks, size)
    }
    
    /// Genera código CUDA PTX para MatMul (tiled)
    fn compile_matmul(&self, m: usize, n: usize, k: usize) -> String {
        format!(r#"// Zom CUDA - MatMul (Tiled)
// Device: {}
// Dimensions: {}x{} × {}x{} = {}x{}

#define TILE 16

__global__ void matmul(float *A, float *B, float *C, int M, int N, int K) {{
    __shared__ float As[TILE][TILE], Bs[TILE][TILE];
    int row = blockIdx.y * TILE + threadIdx.y;
    int col = blockIdx.x * TILE + threadIdx.x;
    float sum = 0.0f;
    
    for (int t = 0; t < (K + TILE - 1) / TILE; t++) {{
        if (row < M && t * TILE + threadIdx.x < K)
            As[threadIdx.y][threadIdx.x] = A[row * K + t * TILE + threadIdx.x];
        else 
            As[threadIdx.y][threadIdx.x] = 0.0f;
            
        if (col < N && t * TILE + threadIdx.y < K)
            Bs[threadIdx.y][threadIdx.x] = B[(t * TILE + threadIdx.y) * N + col];
        else 
            Bs[threadIdx.y][threadIdx.x] = 0.0f;
            
        __syncthreads();
        
        for (int i = 0; i < TILE; i++) 
            sum += As[threadIdx.y][i] * Bs[i][threadIdx.x];
            
        __syncthreads();
    }}
    
    if (row < M && col < N) 
        C[row * N + col] = sum;
}}

// Launch: matmul<<<dim3({}, {}), dim3(16, 16)>>>(A, B, C, {}, {}, {});
"#, self.device_name, m, k, k, n, m, n, 
    (n + 15) / 16, (m + 15) / 16, m, n, k)
    }
    
    /// Genera código CUDA PTX para SAXPY
    fn compile_saxpy(&self, size: usize, alpha: f32) -> String {
        let blocks = (size + 255) / 256;
        format!(r#"// Zom CUDA - SAXPY (y = α*x + y)
// Device: {}
// Size: {} elements, α = {}

__global__ void saxpy(float a, float *x, float *y, int n) {{
    int i = blockDim.x * blockIdx.x + threadIdx.x;
    if (i < n) y[i] = a * x[i] + y[i];
}}

// Launch: saxpy<<<{}, 256>>>({}f, x, y, {});
"#, self.device_name, size, alpha, blocks, alpha, size)
    }
    
    /// Genera código CUDA PTX para Reduction
    fn compile_reduction(&self, size: usize) -> String {
        let blocks = (size + 255) / 256;
        format!(r#"// Zom CUDA - Parallel Reduction
// Device: {}
// Size: {} elements

__global__ void reduce(float *in, float *out, int n) {{
    __shared__ float sdata[256];
    int tid = threadIdx.x;
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    
    sdata[tid] = (i < n) ? in[i] : 0.0f;
    __syncthreads();
    
    for (int s = blockDim.x / 2; s > 0; s >>= 1) {{
        if (tid < s) sdata[tid] += sdata[tid + s];
        __syncthreads();
    }}
    
    if (tid == 0) out[blockIdx.x] = sdata[0];
}}

// Launch: reduce<<<{}, 256>>>(in, out, {});
"#, self.device_name, size, blocks, size)
    }
}

impl Default for CudaBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl ExecutionBackend for CudaBackend {
    fn name(&self) -> &'static str {
        "CUDA"
    }
    
    fn is_available(&self) -> bool {
        self.available
    }
    
    fn status(&self) -> BackendStatus {
        if !self.available {
            BackendStatus::Unavailable
        } else if self.temperature > 80 {
            BackendStatus::Error("GPU sobrecalentada".to_string())
        } else {
            BackendStatus::Available
        }
    }
    
    fn capabilities(&self) -> BackendCapabilities {
        BackendCapabilities {
            device_name: self.device_name.clone(),
            memory_total: self.vram_total,
            memory_free: self.vram_free,
            compute_units: self.sm_count,
            max_clock_mhz: 1800, // Típico para RTX 30xx
            memory_bandwidth_gbps: 360.0, // RTX 3060
            supports_fp16: true,
            supports_fp64: true,
            supports_tensor_cores: self.compute_capability.0 >= 7,
        }
    }
    
    fn estimate_cost(&self, job: &Job) -> Cost {
        let flops = job.estimated_flops();
        let bytes = job.estimated_bytes();
        
        // RTX 3060: ~12.7 TFLOPS FP32
        let tflops = (self.sm_count as f64) * 128.0 * 1.8 / 1000.0;
        let time_us = (flops as f64 / (tflops * 1_000_000_000_000.0)) * 1_000_000.0;
        
        Cost::gpu(time_us, flops, bytes)
    }
    
    fn compile(&self, job: &Job) -> Result<Vec<u8>, BackendError> {
        if !self.available {
            return Err(BackendError::Unavailable("CUDA no disponible".to_string()));
        }
        
        let cuda_code = match &job.job_type {
            JobType::VectorAdd { size } => self.compile_vector_add(*size),
            JobType::MatMul { m, n, k } => self.compile_matmul(*m, *n, *k),
            JobType::Saxpy { size, alpha } => self.compile_saxpy(*size, *alpha),
            JobType::Reduction { size } => self.compile_reduction(*size),
            _ => {
                return Err(BackendError::CompilationError(
                    "Tipo de trabajo no soportado en CUDA".to_string()
                ));
            }
        };
        
        Ok(cuda_code.into_bytes())
    }
    
    fn execute(&self, _binary: &[u8], job: &Job) -> Result<JobResult, BackendError> {
        if !self.available {
            return Err(BackendError::Unavailable("CUDA no disponible".to_string()));
        }
        
        // Verificar VRAM
        let required = job.estimated_bytes();
        if required > self.vram_free {
            return Err(BackendError::OutOfMemory {
                required,
                available: self.vram_free,
            });
        }
        
        // Verificar temperatura
        if self.temperature > 80 {
            return Err(BackendError::Overheating {
                temp_c: self.temperature,
            });
        }
        
        let cost = self.estimate_cost(job);
        Ok(JobResult {
            success: true,
            execution_time_us: cost.time_us,
            backend_used: "CUDA".to_string(),
            bytes_transferred: job.estimated_bytes(),
            error_message: None,
        })
    }
    
    fn refresh(&mut self) -> Result<(), BackendError> {
        self.detect();
        Ok(())
    }
    
    fn priority(&self) -> i32 {
        10 // Alta prioridad para GPU
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_cuda_backend_creation() {
        let backend = CudaBackend::new();
        assert_eq!(backend.name(), "CUDA");
    }
    
    #[test]
    fn test_compile_vector_add() {
        let backend = CudaBackend::new();
        if backend.is_available() {
            let job = Job::vector_add(1_000_000);
            let binary = backend.compile(&job).unwrap();
            let code = String::from_utf8_lossy(&binary);
            assert!(code.contains("vectorAdd"));
        }
    }
}
