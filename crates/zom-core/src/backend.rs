//! # Backend Trait
//! 
//! El trait central que todos los backends deben implementar.
//! Esta es LA CLAVE de toda la arquitectura Zom.

use crate::cost::Cost;
use crate::job::{Job, JobResult};

/// Estado actual del backend
#[derive(Debug, Clone, PartialEq)]
pub enum BackendStatus {
    /// Backend disponible y listo
    Available,
    /// Backend no disponible (hardware no presente)
    Unavailable,
    /// Backend ocupado (ejecutando otro trabajo)
    Busy,
    /// Backend en modo stub (sin hardware real)
    Stub,
    /// Backend con error
    Error(String),
}

/// Capacidades del backend
#[derive(Debug, Clone, Default)]
pub struct BackendCapabilities {
    /// Nombre del dispositivo
    pub device_name: String,
    /// Memoria total en bytes
    pub memory_total: u64,
    /// Memoria libre en bytes
    pub memory_free: u64,
    /// Compute units / SM count
    pub compute_units: u32,
    /// Clock máximo en MHz
    pub max_clock_mhz: u32,
    /// Bandwidth de memoria en GB/s
    pub memory_bandwidth_gbps: f32,
    /// Soporta FP16
    pub supports_fp16: bool,
    /// Soporta FP64
    pub supports_fp64: bool,
    /// Soporta tensores
    pub supports_tensor_cores: bool,
}

/// El trait central que todos los backends implementan
/// 
/// # Ejemplo
/// 
/// ```rust,ignore
/// pub struct CudaBackend;
/// 
/// impl ExecutionBackend for CudaBackend {
///     fn name(&self) -> &'static str { "CUDA" }
///     fn is_available(&self) -> bool { cuda_device_count() > 0 }
///     // ...
/// }
/// ```
pub trait ExecutionBackend: Send + Sync {
    /// Nombre del backend (ej: "CUDA", "ROCm", "CPU")
    fn name(&self) -> &'static str;
    
    /// Identificador único del backend
    fn id(&self) -> &'static str {
        self.name()
    }
    
    /// ¿El backend está disponible?
    fn is_available(&self) -> bool;
    
    /// Estado actual del backend
    fn status(&self) -> BackendStatus {
        if self.is_available() {
            BackendStatus::Available
        } else {
            BackendStatus::Unavailable
        }
    }
    
    /// Capacidades del hardware
    fn capabilities(&self) -> BackendCapabilities;
    
    /// Estima el costo de ejecutar un trabajo
    fn estimate_cost(&self, job: &Job) -> Cost;
    
    /// Compila un trabajo a binario ejecutable
    fn compile(&self, job: &Job) -> Result<Vec<u8>, BackendError>;
    
    /// Ejecuta un trabajo compilado
    fn execute(&self, binary: &[u8], job: &Job) -> Result<JobResult, BackendError>;
    
    /// Compila y ejecuta en un solo paso
    fn compile_and_execute(&self, job: &Job) -> Result<JobResult, BackendError> {
        let binary = self.compile(job)?;
        self.execute(&binary, job)
    }
    
    /// Refresca el estado del backend (temperatura, memoria, etc.)
    fn refresh(&mut self) -> Result<(), BackendError> {
        Ok(())
    }
    
    /// Prioridad del backend (mayor = preferido)
    fn priority(&self) -> i32 {
        0
    }
}

/// Errores del backend
#[derive(Debug, Clone, thiserror::Error)]
pub enum BackendError {
    #[error("Backend no disponible: {0}")]
    Unavailable(String),
    
    #[error("Error de compilación: {0}")]
    CompilationError(String),
    
    #[error("Error de ejecución: {0}")]
    ExecutionError(String),
    
    #[error("Memoria insuficiente: necesita {required} bytes, disponible {available} bytes")]
    OutOfMemory { required: u64, available: u64 },
    
    #[error("Timeout: operación excedió {timeout_ms} ms")]
    Timeout { timeout_ms: u64 },
    
    #[error("Hardware sobrecalentado: {temp_c}°C")]
    Overheating { temp_c: u32 },
    
    #[error("Error interno: {0}")]
    Internal(String),
}

/// Registro de backends disponibles
pub struct BackendRegistry {
    backends: Vec<Box<dyn ExecutionBackend>>,
}

impl BackendRegistry {
    /// Crea un nuevo registro vacío
    pub fn new() -> Self {
        Self { backends: Vec::new() }
    }
    
    /// Registra un backend
    pub fn register<B: ExecutionBackend + 'static>(&mut self, backend: B) {
        self.backends.push(Box::new(backend));
    }
    
    /// Obtiene todos los backends disponibles
    pub fn available(&self) -> Vec<&dyn ExecutionBackend> {
        self.backends
            .iter()
            .filter(|b| b.is_available())
            .map(|b| b.as_ref())
            .collect()
    }
    
    /// Obtiene un backend por nombre
    pub fn get(&self, name: &str) -> Option<&dyn ExecutionBackend> {
        self.backends
            .iter()
            .find(|b| b.name() == name)
            .map(|b| b.as_ref())
    }
    
    /// Obtiene el mejor backend para un trabajo
    pub fn best_for(&self, job: &Job) -> Option<&dyn ExecutionBackend> {
        self.available()
            .into_iter()
            .min_by(|a, b| {
                let cost_a = a.estimate_cost(job);
                let cost_b = b.estimate_cost(job);
                cost_a.total().partial_cmp(&cost_b.total()).unwrap()
            })
    }
    
    /// Lista todos los backends (disponibles o no)
    pub fn all(&self) -> &[Box<dyn ExecutionBackend>] {
        &self.backends
    }
}

impl Default for BackendRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    struct MockBackend {
        available: bool,
    }
    
    impl ExecutionBackend for MockBackend {
        fn name(&self) -> &'static str { "Mock" }
        fn is_available(&self) -> bool { self.available }
        fn capabilities(&self) -> BackendCapabilities { BackendCapabilities::default() }
        fn estimate_cost(&self, _job: &Job) -> Cost { Cost::default() }
        fn compile(&self, _job: &Job) -> Result<Vec<u8>, BackendError> { Ok(vec![]) }
        fn execute(&self, _binary: &[u8], _job: &Job) -> Result<JobResult, BackendError> {
            Ok(JobResult::default())
        }
    }
    
    #[test]
    fn test_registry() {
        let mut registry = BackendRegistry::new();
        registry.register(MockBackend { available: true });
        registry.register(MockBackend { available: false });
        
        assert_eq!(registry.available().len(), 1);
        assert_eq!(registry.all().len(), 2);
    }
}
