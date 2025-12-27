//! # Cost Model
//! 
//! Modelo de costos para decisiones CPU↔GPU.
//! Basado en métricas reales, no heurísticas.

/// Costo estimado de una operación
#[derive(Debug, Clone, Default)]
pub struct Cost {
    /// Tiempo estimado en microsegundos
    pub time_us: f64,
    /// Energía estimada en mJ
    pub energy_mj: f64,
    /// Transferencia de datos en bytes
    pub transfer_bytes: u64,
    /// FLOPs requeridos
    pub flops: u64,
    /// Latencia de inicio en microsegundos
    pub launch_latency_us: f64,
}

impl Cost {
    /// Crea un costo para operación CPU
    pub fn cpu(time_us: f64, flops: u64) -> Self {
        Self {
            time_us,
            flops,
            energy_mj: time_us * 0.1, // ~100mW para CPU
            transfer_bytes: 0,
            launch_latency_us: 0.0,
        }
    }
    
    /// Crea un costo para operación GPU
    pub fn gpu(time_us: f64, flops: u64, transfer_bytes: u64) -> Self {
        Self {
            time_us,
            flops,
            energy_mj: time_us * 0.5, // ~500mW para GPU
            transfer_bytes,
            launch_latency_us: 10.0, // ~10µs latencia de kernel launch
        }
    }
    
    /// Costo total (tiempo + overhead de transferencia)
    pub fn total(&self) -> f64 {
        self.time_us + self.launch_latency_us + (self.transfer_bytes as f64 / 16_000_000_000.0 * 1_000_000.0)
    }
    
    /// Intensidad computacional (FLOPs por byte)
    pub fn compute_intensity(&self) -> f64 {
        if self.transfer_bytes == 0 {
            return f64::MAX;
        }
        self.flops as f64 / self.transfer_bytes as f64
    }
    
    /// ¿Vale la pena usar GPU?
    pub fn gpu_worthwhile(&self, cpu_cost: &Cost) -> bool {
        self.total() < cpu_cost.total()
    }
}

/// Modelo de costos configurable
#[derive(Debug, Clone)]
pub struct CostModel {
    /// Umbral mínimo de elementos para GPU
    pub min_elements_gpu: usize,
    /// Umbral de intensidad computacional para GPU
    pub min_compute_intensity: f64,
    /// Bandwidth PCIe en GB/s
    pub pcie_bandwidth_gbps: f64,
    /// Latencia de kernel launch en µs
    pub kernel_launch_latency_us: f64,
}

impl Default for CostModel {
    fn default() -> Self {
        Self {
            min_elements_gpu: 100_000,
            min_compute_intensity: 0.5,
            pcie_bandwidth_gbps: 16.0, // PCIe 4.0 x16
            kernel_launch_latency_us: 10.0,
        }
    }
}

impl CostModel {
    /// Estima costo de transferencia PCIe
    pub fn transfer_cost_us(&self, bytes: u64) -> f64 {
        (bytes as f64 / (self.pcie_bandwidth_gbps * 1_000_000_000.0)) * 1_000_000.0
    }
    
    /// ¿Debería usar GPU para esta operación?
    pub fn should_use_gpu(&self, elements: usize, flops: u64, bytes: u64) -> bool {
        if elements < self.min_elements_gpu {
            return false;
        }
        
        let intensity = flops as f64 / bytes as f64;
        intensity >= self.min_compute_intensity
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_cost_comparison() {
        let cpu = Cost::cpu(1000.0, 1_000_000);
        let gpu = Cost::gpu(100.0, 1_000_000, 1_000_000);
        
        assert!(gpu.gpu_worthwhile(&cpu));
    }
    
    #[test]
    fn test_compute_intensity() {
        let cost = Cost::gpu(100.0, 1_000_000, 1000);
        assert_eq!(cost.compute_intensity(), 1000.0);
    }
}
