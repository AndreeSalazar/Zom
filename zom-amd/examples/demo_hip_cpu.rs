//! # Demo: ADead-BIB + HIP-CPU Integration
//! 
//! Demuestra los nuevos comportamientos de Zom-AMD:
//! - Compilación directa a binario
//! - Optimizaciones automáticas
//! - Benchmarks compatibles con ROCm
//! 
//! Ejecutar: cargo run --example demo_hip_cpu

use zom_amd::{
    AmdCodegen, CodegenBuilder, AmdMode,
    benchmark::{BenchmarkSuite, RocmComparator},
    optimizer::{Optimizer, OptimizerConfig, OptLevel},
    hip_cpu::{HipCpuRuntime, Dim3},
    system_info,
};

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════════════════╗");
    println!("║           Zom-AMD: ADead-BIB + HIP-CPU Demo                                  ║");
    println!("║           Ryzen 5 5600X Optimized                                            ║");
    println!("╚══════════════════════════════════════════════════════════════════════════════╝\n");
    
    // 1. Mostrar información del sistema
    println!("=== Sistema Detectado ===");
    println!("{}\n", system_info());
    
    // 2. Demostrar compilación con optimizaciones
    demo_compilation();
    
    // 3. Demostrar HIP-CPU runtime
    demo_hip_cpu_runtime();
    
    // 4. Ejecutar benchmarks
    demo_benchmarks();
    
    // 5. Comparación ROCm (simulada sin GPU)
    demo_rocm_comparison();
    
    println!("\n✅ Demo completado exitosamente!");
}

/// Demuestra compilación ADead-BIB → Binario con optimizaciones
fn demo_compilation() {
    println!("=== Compilación ADead-BIB + Optimizaciones ===\n");
    
    // Código ADead-BIB de ejemplo
    let source = r#"
fn main() {
    // Vector operations - será vectorizado automáticamente
    let size = 1000000
    let a = [1.0; size]
    let b = [2.0; size]
    let c = [0.0; size]
    
    // Loop vectorizable
    for i in 0..size {
        c[i] = a[i] + b[i]
    }
    
    // Reducción paralela
    let sum = 0.0
    for i in 0..size {
        sum = sum + c[i]
    }
    
    println("Suma total: ", sum)
}
"#;
    
    // Crear codegen con optimizaciones para Ryzen 5 5600X
    let codegen = CodegenBuilder::new()
        .cpu_mode()
        .opt_level(3)
        .emit_hex(true)
        .emit_hip(true)
        .build();
    
    println!("Modo detectado: {:?}", codegen.mode());
    println!("Compilando código ADead-BIB...\n");
    
    match codegen.compile_source(source) {
        Ok(result) => {
            println!("✓ Compilación exitosa!");
            println!("  - Tamaño binario: {} bytes", result.binary.len());
            println!("  - Kernels generados: {}", result.stats.kernel_count);
            println!("  - Tiempo de compilación: {} ms", result.stats.compile_time_ms);
            
            if let Some(hex) = &result.hex {
                println!("  - HEX generado: {} caracteres", hex.len());
                // Mostrar primeras líneas del HEX
                println!("\n  Primeras líneas del HEX:");
                for line in hex.lines().take(5) {
                    println!("    {}", line);
                }
            }
        }
        Err(e) => {
            println!("✗ Error de compilación: {}", e);
        }
    }
    
    // Mostrar optimizaciones aplicadas
    println!("\n--- Optimizaciones Aplicadas ---");
    let mut optimizer = Optimizer::new(OptimizerConfig::ryzen_5600x());
    let ir = vec![0xAD, 0xEA, 0xD0, 0x00, 0x01]; // IR de ejemplo
    
    if let Ok(optimized) = optimizer.optimize(&ir) {
        let stats = optimizer.stats();
        println!("  - Vectorizaciones: {}", stats.vectorizations);
        println!("  - Fusiones de kernel: {}", stats.kernel_fusions);
        println!("  - Tilings aplicados: {}", stats.tilings);
        println!("  - Speedup estimado: {:.1}x", stats.estimated_speedup);
        println!("  - Reducción de instrucciones: {:.1}%", stats.instruction_reduction);
        println!("  - IR original: {} bytes → optimizado: {} bytes", ir.len(), optimized.len());
    }
    
    println!();
}

/// Demuestra el runtime HIP-CPU
fn demo_hip_cpu_runtime() {
    println!("=== HIP-CPU Runtime Demo ===\n");
    
    let runtime = HipCpuRuntime::new();
    let info = runtime.device_info();
    
    println!("Dispositivo: {}", info.name);
    println!("Compute Units (threads): {}", info.compute_units);
    println!("Max threads por bloque: {}", info.max_threads_per_block);
    println!("Memoria compartida: {} KB", info.max_shared_memory / 1024);
    
    // Demostrar lanzamiento de kernel
    println!("\nLanzando kernel de ejemplo...");
    
    let counter = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counter_clone = std::sync::Arc::clone(&counter);
    
    let start = std::time::Instant::now();
    
    runtime.launch_kernel(
        Dim3::linear(16),   // 16 bloques
        Dim3::linear(256),  // 256 threads por bloque
        move |ctx| {
            // Cada thread incrementa el contador
            counter_clone.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        },
    );
    
    let elapsed = start.elapsed();
    let total_threads = counter.load(std::sync::atomic::Ordering::Relaxed);
    
    println!("  - Threads ejecutados: {}", total_threads);
    println!("  - Tiempo: {:.3} ms", elapsed.as_secs_f64() * 1000.0);
    println!("  - Throughput: {:.2} M threads/s", total_threads as f64 / elapsed.as_secs_f64() / 1_000_000.0);
    
    println!();
}

/// Ejecuta benchmarks
fn demo_benchmarks() {
    println!("=== Benchmarks ===\n");
    
    let mut suite = BenchmarkSuite::new()
        .with_iterations(5)
        .with_warmup(2);
    
    // Tamaños de prueba
    let sizes = vec![10_000, 100_000, 1_000_000];
    
    println!("Ejecutando benchmarks con tamaños: {:?}\n", sizes);
    
    let results = suite.run_all(&sizes);
    
    // Mostrar reporte
    println!("{}", suite.generate_report());
}

/// Demuestra comparación ROCm (CPU vs GPU simulado)
fn demo_rocm_comparison() {
    println!("=== Comparación ROCm: HIP-CPU vs HIP-GPU ===\n");
    println!("(GPU simulada - sin hardware AMD detectado)\n");
    
    let mut comparator = RocmComparator::new();
    
    // Ejecutar en CPU
    comparator.run_cpu(&[100_000]);
    
    // Simular GPU
    comparator.run_gpu(&[100_000]);
    
    // Mostrar comparación
    println!("{}", comparator.compare());
    
    println!("Nota: Cuando tengas GPU AMD (RX 6000/7000), los resultados");
    println!("      de HIP-GPU serán reales en lugar de simulados.");
}
