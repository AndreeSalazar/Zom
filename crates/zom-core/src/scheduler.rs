//! # Scheduler
//! 
//! El scheduler decide qué backend usar para cada trabajo.
//! Implementa políticas deterministas y configurables.

use crate::backend::{ExecutionBackend, BackendRegistry};
use crate::cost::CostModel;
use crate::job::Job;

/// Política de scheduling
#[derive(Debug, Clone, PartialEq)]
pub enum SchedulerPolicy {
    /// Siempre CPU
    CpuOnly,
    /// Siempre GPU (si disponible)
    GpuPreferred,
    /// Decisión automática basada en costo
    Auto,
    /// Forzar un backend específico
    Force(String),
}

impl Default for SchedulerPolicy {
    fn default() -> Self {
        Self::Auto
    }
}

/// Razón de la decisión del scheduler
#[derive(Debug, Clone)]
pub enum SchedulerDecision {
    /// Usar CPU
    UseCpu { reason: String },
    /// Usar GPU
    UseGpu { backend: String, reason: String },
    /// No hay backend disponible
    NoBackend { reason: String },
}

/// El scheduler central
pub struct Scheduler {
    /// Política de scheduling
    policy: SchedulerPolicy,
    /// Modelo de costos
    cost_model: CostModel,
    /// Registro de backends
    registry: BackendRegistry,
}

impl Scheduler {
    /// Crea un nuevo scheduler
    pub fn new() -> Self {
        Self {
            policy: SchedulerPolicy::Auto,
            cost_model: CostModel::default(),
            registry: BackendRegistry::new(),
        }
    }
    
    /// Crea scheduler con política específica
    pub fn with_policy(policy: SchedulerPolicy) -> Self {
        Self {
            policy,
            cost_model: CostModel::default(),
            registry: BackendRegistry::new(),
        }
    }
    
    /// Registra un backend
    pub fn register<B: ExecutionBackend + 'static>(&mut self, backend: B) {
        self.registry.register(backend);
    }
    
    /// Cambia la política
    pub fn set_policy(&mut self, policy: SchedulerPolicy) {
        self.policy = policy;
    }
    
    /// Selecciona el mejor backend para un trabajo
    pub fn select(&self, job: &Job) -> SchedulerDecision {
        // 1. Verificar política forzada
        match &self.policy {
            SchedulerPolicy::CpuOnly => {
                return SchedulerDecision::UseCpu {
                    reason: "Política: CpuOnly".to_string(),
                };
            }
            SchedulerPolicy::Force(name) => {
                if let Some(_backend) = self.registry.get(name) {
                    return SchedulerDecision::UseGpu {
                        backend: name.clone(),
                        reason: format!("Política: Force({})", name),
                    };
                } else {
                    return SchedulerDecision::NoBackend {
                        reason: format!("Backend '{}' no encontrado", name),
                    };
                }
            }
            _ => {}
        }
        
        // 2. Obtener backends disponibles
        let available = self.registry.available();
        if available.is_empty() {
            return SchedulerDecision::UseCpu {
                reason: "No hay backends GPU disponibles".to_string(),
            };
        }
        
        // 3. Verificar si vale la pena usar GPU
        let elements = match &job.job_type {
            crate::job::JobType::VectorAdd { size } => *size,
            crate::job::JobType::MatMul { m, n, .. } => m * n,
            crate::job::JobType::Saxpy { size, .. } => *size,
            crate::job::JobType::Reduction { size } => *size,
            crate::job::JobType::Conv2D { batch, channels, height, width, .. } => {
                batch * channels * height * width
            }
            crate::job::JobType::Custom { .. } => 0,
        };
        
        if elements < self.cost_model.min_elements_gpu {
            return SchedulerDecision::UseCpu {
                reason: format!(
                    "Datos pequeños: {} < {} elementos",
                    elements, self.cost_model.min_elements_gpu
                ),
            };
        }
        
        // 4. Verificar intensidad computacional
        let intensity = job.compute_intensity();
        if intensity < self.cost_model.min_compute_intensity {
            return SchedulerDecision::UseCpu {
                reason: format!(
                    "Baja intensidad: {:.2} < {:.2} FLOPs/byte",
                    intensity, self.cost_model.min_compute_intensity
                ),
            };
        }
        
        // 5. Seleccionar mejor backend GPU
        if let Some(best) = self.registry.best_for(job) {
            return SchedulerDecision::UseGpu {
                backend: best.name().to_string(),
                reason: format!(
                    "Alta intensidad: {:.2} FLOPs/byte, {} elementos",
                    intensity, elements
                ),
            };
        }
        
        SchedulerDecision::UseCpu {
            reason: "Fallback a CPU".to_string(),
        }
    }
    
    /// Ejecuta un trabajo en el mejor backend
    pub fn execute(&self, job: &Job) -> Result<crate::job::JobResult, crate::backend::BackendError> {
        let decision = self.select(job);
        
        match decision {
            SchedulerDecision::UseCpu { .. } => {
                // Buscar backend CPU
                if let Some(cpu) = self.registry.get("CPU") {
                    cpu.compile_and_execute(job)
                } else {
                    Err(crate::backend::BackendError::Unavailable(
                        "Backend CPU no registrado".to_string()
                    ))
                }
            }
            SchedulerDecision::UseGpu { backend, .. } => {
                if let Some(gpu) = self.registry.get(&backend) {
                    gpu.compile_and_execute(job)
                } else {
                    Err(crate::backend::BackendError::Unavailable(
                        format!("Backend {} no encontrado", backend)
                    ))
                }
            }
            SchedulerDecision::NoBackend { reason } => {
                Err(crate::backend::BackendError::Unavailable(reason))
            }
        }
    }
    
    /// Obtiene el registro de backends
    pub fn registry(&self) -> &BackendRegistry {
        &self.registry
    }
    
    /// Obtiene el registro de backends (mutable)
    pub fn registry_mut(&mut self) -> &mut BackendRegistry {
        &mut self.registry
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_scheduler_cpu_only() {
        let scheduler = Scheduler::with_policy(SchedulerPolicy::CpuOnly);
        let job = Job::matmul(1000, 1000, 1000);
        
        match scheduler.select(&job) {
            SchedulerDecision::UseCpu { .. } => {}
            _ => panic!("Debería usar CPU"),
        }
    }
    
    #[test]
    fn test_small_data_uses_cpu() {
        let scheduler = Scheduler::new();
        let job = Job::vector_add(100); // Muy pequeño
        
        match scheduler.select(&job) {
            SchedulerDecision::UseCpu { reason } => {
                assert!(reason.contains("pequeños"));
            }
            _ => panic!("Datos pequeños deberían usar CPU"),
        }
    }
}
