//! # Zom CLI
//! 
//! Interfaz de línea de comandos para Zom.
//! Fácil de usar, potente, multi-backend.

use zom_runtime::ZomRuntime;
use zom_core::{Job, SchedulerPolicy};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let command = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    
    match command {
        "run" | "exec" => {
            let op = args.get(2).map(|s| s.as_str()).unwrap_or("vectoradd");
            let size: usize = args.get(3)
                .and_then(|s| s.parse().ok())
                .unwrap_or(1_000_000);
            
            run_operation(op, size, &args);
        }
        "backends" | "list" => {
            list_backends();
        }
        "status" => {
            show_status();
        }
        "rocm" => {
            // Modo ROCm stub para desarrollo
            run_rocm_stub(&args);
        }
        "bench" | "benchmark" => {
            run_benchmark(&args);
        }
        "help" | "--help" | "-h" | _ => {
            print_help();
        }
    }
}

fn run_operation(op: &str, size: usize, args: &[String]) {
    let policy = if args.iter().any(|a| a == "--cpu") {
        SchedulerPolicy::CpuOnly
    } else if args.iter().any(|a| a == "--cuda") {
        SchedulerPolicy::Force("CUDA".to_string())
    } else if args.iter().any(|a| a == "--rocm") {
        SchedulerPolicy::Force("ROCm".to_string())
    } else {
        SchedulerPolicy::Auto
    };
    
    let runtime = ZomRuntime::with_policy(policy);
    
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║                      Zom Execution                           ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();
    
    let job = match op {
        "matmul" => {
            let n = (size as f64).sqrt() as usize;
            println!("📊 Operation: MatMul {}x{}", n, n);
            Job::matmul(n, n, n)
        }
        "saxpy" => {
            println!("📊 Operation: SAXPY ({} elements)", size);
            Job::saxpy(size, 2.5)
        }
        "reduce" | "reduction" => {
            println!("📊 Operation: Reduction ({} elements)", size);
            Job::reduction(size)
        }
        "vectoradd" | _ => {
            println!("📊 Operation: VectorAdd ({} elements)", size);
            Job::vector_add(size)
        }
    };
    
    println!("   FLOPs: {}", job.estimated_flops());
    println!("   Bytes: {}", job.estimated_bytes());
    println!("   Intensity: {:.2} FLOPs/byte", job.compute_intensity());
    println!();
    
    match runtime.run(&job) {
        Ok(result) => {
            println!("✅ Success!");
            println!("   Backend: {}", result.backend_used);
            println!("   Time: {:.2} µs", result.execution_time_us);
            println!("   Transferred: {} bytes", result.bytes_transferred);
        }
        Err(e) => {
            println!("❌ Error: {}", e);
        }
    }
}

fn list_backends() {
    let runtime = ZomRuntime::new();
    
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║                    Available Backends                        ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();
    
    for backend in runtime.list_backends() {
        println!("  {}", backend);
    }
}

fn show_status() {
    let runtime = ZomRuntime::new();
    runtime.print_status();
}

fn run_rocm_stub(args: &[String]) {
    let op = args.get(2).map(|s| s.as_str()).unwrap_or("matmul");
    let size: usize = args.get(3)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1_000_000);
    
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║                    ROCm Stub Mode                            ║");
    println!("║           (Desarrollo sin GPU AMD)                           ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();
    
    let runtime = ZomRuntime::rocm_stub();
    
    let job = match op {
        "matmul" => {
            let n = (size as f64).sqrt() as usize;
            println!("📊 Operation: MatMul {}x{}", n, n);
            Job::matmul(n, n, n)
        }
        _ => {
            println!("📊 Operation: VectorAdd ({} elements)", size);
            Job::vector_add(size)
        }
    };
    
    // Generar código HIP
    use backend_rocm::RocmBackend;
    use zom_core::ExecutionBackend;
    
    let rocm = RocmBackend::stub();
    match rocm.compile(&job) {
        Ok(binary) => {
            println!();
            println!("📝 Generated HIP Code:");
            println!("─────────────────────────────────────────────────────────────");
            println!("{}", String::from_utf8_lossy(&binary));
            println!("─────────────────────────────────────────────────────────────");
        }
        Err(e) => {
            println!("❌ Compilation error: {}", e);
        }
    }
    
    // Simular ejecución
    match runtime.run(&job) {
        Ok(result) => {
            println!();
            println!("✅ Simulated Execution:");
            println!("   Backend: {}", result.backend_used);
            println!("   Est. Time: {:.2} µs", result.execution_time_us);
        }
        Err(e) => {
            println!("❌ Error: {}", e);
        }
    }
}

fn run_benchmark(args: &[String]) {
    let sizes = [10_000, 100_000, 1_000_000, 10_000_000];
    let ops = ["vectoradd", "matmul", "saxpy", "reduction"];
    
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║                    Zom Benchmark                             ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();
    
    let runtime = ZomRuntime::new();
    
    let selected_op = args.get(2).map(|s| s.as_str());
    
    for op in ops.iter() {
        if let Some(sel) = selected_op {
            if sel != *op { continue; }
        }
        
        println!("📊 {}", op.to_uppercase());
        println!("─────────────────────────────────────────────────────────────");
        
        for size in sizes.iter() {
            let job = match *op {
                "matmul" => {
                    let n = (*size as f64).sqrt() as usize;
                    Job::matmul(n, n, n)
                }
                "saxpy" => Job::saxpy(*size, 2.5),
                "reduction" => Job::reduction(*size),
                _ => Job::vector_add(*size),
            };
            
            match runtime.run(&job) {
                Ok(result) => {
                    let gflops = job.estimated_flops() as f64 / result.execution_time_us / 1000.0;
                    println!("   {:>10} elements | {:>10.2} µs | {:>8.2} GFLOPS | {}", 
                        size, result.execution_time_us, gflops, result.backend_used);
                }
                Err(e) => {
                    println!("   {:>10} elements | ERROR: {}", size, e);
                }
            }
        }
        println!();
    }
}

fn print_help() {
    println!(r#"
╔══════════════════════════════════════════════════════════════╗
║                         ZOM v0.1.0                           ║
║            Zero Overhead Multi-backend Execution             ║
╠══════════════════════════════════════════════════════════════╣
║  Arquitectura: ADead-BIB Core + Backends extraíbles          ║
║  Backends: CPU | CUDA | ROCm                                 ║
╚══════════════════════════════════════════════════════════════╝

USAGE:
    zom <COMMAND> [OPTIONS]

COMMANDS:
    run <op> [size]     Execute an operation
                        ops: vectoradd, matmul, saxpy, reduction
                        
    backends            List available backends
    
    status              Show runtime status
    
    rocm <op> [size]    Run in ROCm stub mode (no AMD GPU needed)
    
    bench [op]          Run benchmarks

OPTIONS:
    --cpu               Force CPU execution
    --cuda              Force CUDA execution
    --rocm              Force ROCm execution

EXAMPLES:
    zom run vectoradd 1000000
    zom run matmul 1000000 --cuda
    zom rocm matmul 1000000
    zom bench
    zom status

PHILOSOPHY:
    > Zom Core does NOT depend on CUDA or ROCm.
    > CUDA/ROCm depend on Zom Core.
    
    This is senior design. The core is backend-agnostic.
"#);
}
