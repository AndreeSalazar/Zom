<div align="center">

# 🧟 ZOM

**Zero Overhead Multi-backend Compiler**

[![Made in Peru](https://img.shields.io/badge/Made%20in-Peru-red?style=for-the-badge)](https://github.com/ADeadBIB/Zom)
[![Rust](https://img.shields.io/badge/100%25-Rust-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-Dual-blue?style=for-the-badge)](LICENSE)
[![Binary](https://img.shields.io/badge/Binary-~1.5KB-green?style=for-the-badge)](https://github.com/ADeadBIB/Zom)

*ADead-BIB Core + Multi-Backend GPU Acceleration (CUDA/ROCm/Vulkan)*

```
┌─────────────────────────────────────────────────────────────────────────────┐
│  🧠 ADead-BIB: The brain - compiles directly to native x86-64 binaries      │
│  🔌 Backends: Pluggable GPU acceleration (NVIDIA CUDA, AMD ROCm, Vulkan)    │
│  🎯 Philosophy: The core doesn't depend on backends. Backends depend on it. │
└─────────────────────────────────────────────────────────────────────────────┘
```

</div>

---

## 🎯 What is Zom?

**Zom** is a high-performance compiler system that combines:

- **ADead-BIB** - A programming language that compiles directly to native x86-64 machine code (~1.5 KB binaries!)
- **Multi-Backend GPU Support** - CUDA (NVIDIA), ROCm (AMD), and Vulkan acceleration
- **Zero Overhead** - No VM, no bytecode, no garbage collector, no runtime

### Why "Zom"?

Like a zombie that never stops, Zom keeps running with minimal resources. Dead simple, yet unstoppable.

---

## 💻 Development Hardware

| Component | Specification |
|-----------|---------------|
| **CPU** | AMD Ryzen 5 5600X (6 cores, 12 threads) |
| **GPU** | NVIDIA GeForce RTX 3060 12GB |
| **RAM** | 16 GB DDR4 |
| **OS** | Windows 11 |

### A Note on AMD GPU Support 🔴

> *"Dear AMD, I've built full ROCm/HIP-CPU integration for your platform without owning any AMD GPU hardware. The code is ready, tested with CPU fallback, and waiting. If you'd like to see this project fully support your GPUs with real hardware testing... well, my mailbox is always open for GPU donations. Just saying."* 😉
>
> — The Developer, currently running benchmarks on an RTX 3060

**Current Status:**
- ✅ **CUDA Backend** - Fully functional (RTX 3060)
- ✅ **ROCm Backend** - Complete with HIP-CPU fallback (no AMD GPU)
- ✅ **Vulkan Backend** - Cross-platform compute
- 🔄 **HIP-GPU** - Ready, awaiting AMD hardware for real testing

---

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              ZOM ARCHITECTURE                               │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   Source Code (.adB)                                                        │
│         │                                                                   │
│         ▼                                                                   │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  ADead-BIB Core (GPL-2.0)                                           │   │
│   │  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐                │   │
│   │  │  Lexer  │→ │ Parser  │→ │   AST   │→ │ CodeGen │                │   │
│   │  └─────────┘  └─────────┘  └─────────┘  └─────────┘                │   │
│   └─────────────────────────────────┬───────────────────────────────────┘   │
│                                     │                                       │
│                                     ▼                                       │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  Zom Runtime (Scheduler + Cost Model)                               │   │
│   └─────────────────────────────────┬───────────────────────────────────┘   │
│                                     │                                       │
│         ┌───────────────────────────┼───────────────────────────┐           │
│         ▼                           ▼                           ▼           │
│   ┌───────────┐             ┌───────────┐               ┌───────────┐       │
│   │    CPU    │             │   CUDA    │               │   ROCm    │       │
│   │  x86-64   │             │  NVIDIA   │               │    AMD    │       │
│   │  Native   │             │  RTX/GTX  │               │  HIP-CPU  │       │
│   └───────────┘             └───────────┘               └───────────┘       │
│     Apache-2.0                Apache-2.0                  Apache-2.0        │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## 🚀 Quick Start

### Installation

```bash
# Clone the repository
git clone https://github.com/ADeadBIB/Zom.git
cd Zom

# Build everything
cargo build --release

# Install the compiler
cargo install --path .

# Verify installation
adeadc --help
```

### Hello World

```rust
// hello.adB - The simplest program
fn main() {
    println("Hello from Zom!")
}
```

```bash
# Compile and run
adeadc run hello.adB

# Build standalone executable (~1.5 KB!)
adeadc build hello.adB -o hello.exe
```

### GPU Acceleration

```bash
# Run with CUDA (NVIDIA)
zom run matmul 1024 --cuda

# Run with ROCm (AMD) - uses HIP-CPU fallback if no AMD GPU
zom run vectoradd 1000000 --rocm

# Run benchmarks
cargo run -p zom-amd --example demo_hip_cpu
```

---

## 📦 Project Structure

```
Zom/
├── crates/                      # Workspace crates
│   ├── zom-core/               # 🧠 Core compiler (GPL-2.0)
│   ├── zom-ir/                 # Intermediate representation
│   ├── zom-runtime/            # Unified runtime
│   ├── backend-cpu/            # 💻 CPU backend (Apache-2.0)
│   ├── backend-cuda/           # 🟢 NVIDIA CUDA backend
│   ├── backend-rocm/           # 🔴 AMD ROCm backend
│   └── zom-cli/                # Command-line interface
│
├── zom-amd/                     # 🔴 AMD Integration Module
│   ├── core/                   # IR → HIP → Binary
│   ├── codegen/                # AMD opcodes + HEX generation
│   ├── hip_cpu/                # HIP-CPU runtime (Ryzen optimized)
│   ├── hip_gpu/                # HIP-GPU runtime (for AMD GPUs)
│   ├── optimizer/              # Auto-vectorization, tiling
│   ├── benchmark/              # ROCm-compatible benchmarks
│   └── examples/               # Demo applications
│
├── src/rust/                    # ADead-BIB compiler
│   ├── frontend/               # Lexer, Parser, AST
│   ├── backend/                # Code generation
│   │   ├── cpu/               # x86-64 native
│   │   └── gpu/               # Vulkan/SPIR-V
│   └── optimizer/              # SIMD, loop optimization
│
├── external/amd-base/           # AMD ROCm dependencies
│   ├── HIP-CPU/                # HIP runtime for CPU
│   └── ROCm/                   # ROCm base (forked)
│
└── examples/                    # ADead-BIB examples
```

---

## 🔥 ADead-BIB Language

ADead-BIB is the **core language** of Zom - a modern syntax that compiles directly to machine code.

### Features

| Feature | Status | Description |
|---------|--------|-------------|
| **Rust + Python Syntax** | ✅ | Use `fn`/`def`, `let`/direct assignment |
| **Direct Compilation** | ✅ | Generates x86-64 opcodes directly |
| **Full OOP** | ✅ | Classes, inheritance, polymorphism |
| **Traits & Interfaces** | ✅ | Behavior abstraction |
| **Scripts without main()** | ✅ | Direct executable code |
| **Escape Sequences** | ✅ | `\n`, `\t`, `\r` in strings |
| **Playground Mode** | ✅ | Interactive REPL |
| **Ultra-small Binaries** | ✅ | < 2 KB typically |
| **GPU Support** | ✅ | Vulkan + SPIR-V |

### Syntax Examples

```rust
// Variables
let x = 42
const PI = 3

// Functions (Rust-style)
fn add(a: i32, b: i32) -> i32 {
    return a + b
}

// Functions (Python-style)
def multiply(x, y):
    return x * y

// Classes with inheritance
class Animal:
    name = ""
    
    virtual def speak(self):
        print("...")

class Dog extends Animal:
    override def speak(self):
        print("Woof!")

// Structs (Rust-style)
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn distance(&self) -> i32 {
        return self.x + self.y
    }
}
```

### Binary Size Comparison

| Language | Hello World Size |
|----------|------------------|
| **ADead-BIB** | **~1.5 KB** |
| Assembly | ~500 bytes |
| C (MinGW) | ~50 KB |
| Rust | ~150 KB |
| Go | ~2 MB |
| Python (.exe) | ~5 MB |

---

## 🔴 AMD ROCm Integration (zom-amd)

Full AMD support with HIP-CPU fallback for development without AMD hardware.

### Benchmark Results (Ryzen 5 5600X)

```
╔══════════════════════════════════════════════════════════════════════════════╗
║                    Zom-AMD Benchmark Results                                 ║
╠══════════════════════════════════════════════════════════════════════════════╣
║ Compatible with ROCm - HIP-CPU vs HIP-GPU Comparison                         ║
╚══════════════════════════════════════════════════════════════════════════════╝

Benchmark            |       Size |          Time |      GFLOPS |        GB/s
-------------------------------------------------------------------------------------
VectorAdd            |       1.0M |      8.003ms  |     0.12    |     1.50
SAXPY                |       1.0M |     11.146ms  |     0.18    |     1.08
Reduction            |       1.0M |      1.204ms  |     0.83    |     3.32
MatMul 64x64         |       4.0K |      0.156ms  |     3.37    |     0.31
```

### Running AMD Benchmarks

```bash
# Run the HIP-CPU demo
cargo run -p zom-amd --example demo_hip_cpu

# Output includes:
# - System detection (Ryzen 5 5600X, 12 threads)
# - Compilation with optimizations
# - HIP-CPU kernel execution
# - ROCm-compatible benchmarks
# - CPU vs GPU comparison (simulated)
```

---

## 📜 Licenses

| Component | License | Reason |
|-----------|---------|--------|
| **ADead-BIB Core** | GPL-2.0 | Core protected |
| **zom-core** | GPL-2.0 | Core protected |
| **zom-ir** | GPL-2.0 | IR protected |
| **Backends** | Apache-2.0 | Extractable/forkable |
| **zom-amd** | Apache-2.0 | AMD can fork freely |

**Legally clean. Technically elegant. Corporately viable.**

---

## 🛠️ CLI Commands

### ADead-BIB Compiler

```bash
adeadc run file.adB          # Compile and run
adeadc build file.adB        # Build executable
adeadc check file.adB        # Syntax check
adeadc play                  # Interactive REPL
adeadc tiny file.adB         # Ultra-compact binary (<500 bytes)
adeadc gpu                   # Detect GPU
```

### Zom Runtime

```bash
zom backends                 # List available backends
zom status                   # Runtime status
zom bench                    # Run benchmarks
zom run matmul 1024 --cuda   # Run with CUDA
zom run vectoradd --rocm     # Run with ROCm
```

---

## 🤝 Contributing

1. Fork the repository
2. Create your branch: `git checkout -b feature/amazing`
3. Commit changes: `git commit -m 'Add amazing feature'`
4. Push: `git push origin feature/amazing`
5. Open a Pull Request

---

## 📖 Documentation

- **[GUIDE_EN.md](GUIDE_EN.md)** - Complete English guide
- **[GUIA_ES.md](GUIA_ES.md)** - Guía completa en español
- **[ROADMAP.md](ROADMAP.md)** - Future plans

---

## 🇵🇪 Author

**Eddi Andreé Salazar Matos**  
📧 eddi.salazar.dev@gmail.com  
🌍 Made with ❤️ in Peru

---

<div align="center">

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                                                                             │
│   🧟 ZOM - Zero Overhead Multi-backend                                      │
│                                                                             │
│   "Write once, run everywhere... at the speed of assembly"                  │
│                                                                             │
│   ADead-BIB Core │ CUDA │ ROCm │ Vulkan │ Native x86-64                     │
│                                                                             │
│   Binaries so small, they make Assembly jealous.                            │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

[![GitHub](https://img.shields.io/badge/GitHub-ADeadBIB/Zom-black?style=for-the-badge&logo=github)](https://github.com/ADeadBIB/Zom)

</div>
