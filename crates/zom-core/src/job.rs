//! # Job
//! 
//! Representa un trabajo a ejecutar en cualquier backend.

/// Tipo de trabajo
#[derive(Debug, Clone, PartialEq)]
pub enum JobType {
    /// Suma de vectores: C = A + B
    VectorAdd { size: usize },
    /// Multiplicación de matrices: C = A × B
    MatMul { m: usize, n: usize, k: usize },
    /// SAXPY: y = α*x + y
    Saxpy { size: usize, alpha: f32 },
    /// Reducción (suma de elementos)
    Reduction { size: usize },
    /// Convolución 2D
    Conv2D { batch: usize, channels: usize, height: usize, width: usize, kernel: usize },
    /// Código personalizado
    Custom { name: String, code: Vec<u8> },
}

/// Un trabajo a ejecutar
#[derive(Debug, Clone)]
pub struct Job {
    /// Tipo de trabajo
    pub job_type: JobType,
    /// Datos de entrada (punteros o buffers)
    pub inputs: Vec<JobBuffer>,
    /// Datos de salida
    pub outputs: Vec<JobBuffer>,
    /// Preferencia de backend (None = automático)
    pub preferred_backend: Option<String>,
    /// Prioridad (mayor = más urgente)
    pub priority: i32,
}

impl Job {
    /// Crea un nuevo trabajo
    pub fn new(job_type: JobType) -> Self {
        Self {
            job_type,
            inputs: Vec::new(),
            outputs: Vec::new(),
            preferred_backend: None,
            priority: 0,
        }
    }
    
    /// Crea un trabajo de VectorAdd
    pub fn vector_add(size: usize) -> Self {
        Self::new(JobType::VectorAdd { size })
    }
    
    /// Crea un trabajo de MatMul
    pub fn matmul(m: usize, n: usize, k: usize) -> Self {
        Self::new(JobType::MatMul { m, n, k })
    }
    
    /// Crea un trabajo de SAXPY
    pub fn saxpy(size: usize, alpha: f32) -> Self {
        Self::new(JobType::Saxpy { size, alpha })
    }
    
    /// Crea un trabajo de Reduction
    pub fn reduction(size: usize) -> Self {
        Self::new(JobType::Reduction { size })
    }
    
    /// Calcula FLOPs estimados
    pub fn estimated_flops(&self) -> u64 {
        match &self.job_type {
            JobType::VectorAdd { size } => *size as u64,
            JobType::MatMul { m, n, k } => 2 * (*m as u64) * (*n as u64) * (*k as u64),
            JobType::Saxpy { size, .. } => 2 * (*size as u64),
            JobType::Reduction { size } => *size as u64,
            JobType::Conv2D { batch, channels, height, width, kernel } => {
                2 * (*batch as u64) * (*channels as u64) * (*height as u64) * (*width as u64) * (*kernel as u64).pow(2)
            }
            JobType::Custom { .. } => 0,
        }
    }
    
    /// Calcula bytes de transferencia estimados
    pub fn estimated_bytes(&self) -> u64 {
        match &self.job_type {
            JobType::VectorAdd { size } => 3 * (*size as u64) * 4, // 3 vectores de floats
            JobType::MatMul { m, n, k } => {
                ((*m * *k) + (*k * *n) + (*m * *n)) as u64 * 4
            }
            JobType::Saxpy { size, .. } => 2 * (*size as u64) * 4,
            JobType::Reduction { size } => (*size as u64) * 4 + 4,
            JobType::Conv2D { batch, channels, height, width, .. } => {
                2 * (*batch as u64) * (*channels as u64) * (*height as u64) * (*width as u64) * 4
            }
            JobType::Custom { .. } => 0,
        }
    }
    
    /// Intensidad computacional
    pub fn compute_intensity(&self) -> f64 {
        let bytes = self.estimated_bytes();
        if bytes == 0 { return 0.0; }
        self.estimated_flops() as f64 / bytes as f64
    }
}

/// Buffer de datos para un trabajo
#[derive(Debug, Clone)]
pub struct JobBuffer {
    /// Nombre del buffer
    pub name: String,
    /// Tamaño en bytes
    pub size: usize,
    /// Ubicación actual
    pub location: BufferLocation,
}

/// Ubicación de un buffer
#[derive(Debug, Clone, PartialEq)]
pub enum BufferLocation {
    /// En memoria del host (CPU)
    Host,
    /// En memoria del dispositivo (GPU)
    Device,
    /// En ambos (sincronizado)
    Both,
}

/// Resultado de un trabajo
#[derive(Debug, Clone, Default)]
pub struct JobResult {
    /// ¿Éxito?
    pub success: bool,
    /// Tiempo de ejecución en microsegundos
    pub execution_time_us: f64,
    /// Backend usado
    pub backend_used: String,
    /// Bytes transferidos
    pub bytes_transferred: u64,
    /// Mensaje de error (si aplica)
    pub error_message: Option<String>,
}

impl JobResult {
    /// Crea un resultado exitoso
    pub fn success(backend: &str, time_us: f64) -> Self {
        Self {
            success: true,
            execution_time_us: time_us,
            backend_used: backend.to_string(),
            bytes_transferred: 0,
            error_message: None,
        }
    }
    
    /// Crea un resultado de error
    pub fn error(backend: &str, message: &str) -> Self {
        Self {
            success: false,
            execution_time_us: 0.0,
            backend_used: backend.to_string(),
            bytes_transferred: 0,
            error_message: Some(message.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_matmul_flops() {
        let job = Job::matmul(1000, 1000, 1000);
        assert_eq!(job.estimated_flops(), 2_000_000_000);
    }
    
    #[test]
    fn test_compute_intensity() {
        let job = Job::matmul(1000, 1000, 1000);
        // MatMul tiene alta intensidad computacional
        assert!(job.compute_intensity() > 100.0);
    }
}
