//! # Zom Core
//! 
//! El corazón del sistema Zom. Define los traits y estructuras centrales
//! que todos los backends deben implementar.
//! 
//! ## Filosofía
//! 
//! > **Zom Core NO depende de CUDA ni ROCm.**
//! > **CUDA/ROCm dependen de Zom Core.**
//! 
//! Esto es diseño senior. El core es agnóstico al backend.
//! 
//! ## Arquitectura
//! 
//! ```text
//! ┌─────────────────────────────────┐
//! │  Frontend / CLI / API           │
//! └──────────────┬──────────────────┘
//!                ↓
//! ┌─────────────────────────────────┐
//! │  Zom Core                       │
//! │  - Scheduler                    │
//! │  - Cost Model                   │
//! │  - CPU↔GPU Decision             │
//! └──────────────┬──────────────────┘
//!                ↓
//! ┌─────────────────────────────────┐
//! │  Execution Backends             │
//! │  - CPU  │  CUDA  │  ROCm        │
//! └─────────────────────────────────┘
//! ```

pub mod backend;
pub mod cost;
pub mod job;
pub mod scheduler;

pub use backend::{ExecutionBackend, BackendCapabilities, BackendStatus, BackendError, BackendRegistry};
pub use cost::{Cost, CostModel};
pub use job::{Job, JobType, JobResult, BufferLocation, JobBuffer};
pub use scheduler::{Scheduler, SchedulerPolicy, SchedulerDecision};
