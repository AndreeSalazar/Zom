//! # Zom Runtime
//! 
//! Runtime unificado que integra todos los backends.
//! Proporciona una API simple para ejecutar trabajos en cualquier backend.

use zom_core::{Scheduler, SchedulerPolicy, Job, JobResult, BackendError};
use backend_cpu::CpuBackend;
use backend_cuda::CudaBackend;
use backend_rocm::RocmBackend;

/// Runtime Zom - API principal
pub struct ZomRuntime {
    scheduler: Scheduler,
}

impl ZomRuntime {
    /// Crea un nuevo runtime con todos los backends disponibles
    pub fn new() -> Self {
        let mut scheduler = Scheduler::new();
        
        // Registrar backends
        scheduler.register(CpuBackend::new());
        scheduler.register(CudaBackend::new());
        scheduler.register(RocmBackend::new());
        
        Self { scheduler }
    }
    
    /// Crea runtime con política específica
    pub fn with_policy(policy: SchedulerPolicy) -> Self {
        let mut scheduler = Scheduler::with_policy(policy);
        
        scheduler.register(CpuBackend::new());
        scheduler.register(CudaBackend::new());
        scheduler.register(RocmBackend::new());
        
        Self { scheduler }
    }
    
    /// Crea runtime solo con ROCm (para desarrollo sin GPU AMD)
    pub fn rocm_stub() -> Self {
        let mut scheduler = Scheduler::new();
        
        scheduler.register(CpuBackend::new());
        scheduler.register(RocmBackend::stub());
        
        Self { scheduler }
    }
    
    /// Ejecuta un trabajo
    pub fn run(&self, job: &Job) -> Result<JobResult, BackendError> {
        self.scheduler.execute(job)
    }
    
    /// Lista backends disponibles
    pub fn list_backends(&self) -> Vec<String> {
        self.scheduler.registry()
            .all()
            .iter()
            .map(|b| format!("{} [{}]", b.name(), 
                if b.is_available() { "✅" } else { "❌" }))
            .collect()
    }
    
    /// Imprime estado del runtime
    pub fn print_status(&self) {
        println!("╔══════════════════════════════════════════════════════════════╗");
        println!("║                    Zom Runtime v0.1.0                        ║");
        println!("║          Zero Overhead Multi-backend Execution               ║");
        println!("╠══════════════════════════════════════════════════════════════╣");
        println!("║ Backends:                                                    ║");
        
        for backend in self.scheduler.registry().all() {
            let status = if backend.is_available() { "✅" } else { "❌" };
            let caps = backend.capabilities();
            println!("║   {} {} - {}", status, backend.name(), caps.device_name);
            
            if backend.is_available() && caps.memory_total > 0 {
                println!("║      Memory: {} MB | CUs: {}", 
                    caps.memory_total / (1024 * 1024),
                    caps.compute_units);
            }
        }
        
        println!("╚══════════════════════════════════════════════════════════════╝");
    }
}

impl Default for ZomRuntime {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_runtime_creation() {
        let runtime = ZomRuntime::new();
        let backends = runtime.list_backends();
        assert!(backends.len() >= 1); // Al menos CPU
    }
    
    #[test]
    fn test_rocm_stub_runtime() {
        let runtime = ZomRuntime::rocm_stub();
        let backends = runtime.list_backends();
        assert!(backends.iter().any(|b| b.contains("ROCm")));
    }
}
