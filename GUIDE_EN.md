# 📖 Zom & ADead-BIB Complete Guide

> **The Zero Overhead Multi-backend Compiler System**

---

## Table of Contents

1. [Introduction](#introduction)
2. [Installation](#installation)
3. [ADead-BIB Language](#adead-bib-language)
4. [Zom Backends](#zom-backends)
5. [CLI Commands](#cli-commands)
6. [Examples](#examples)
7. [GPU Acceleration](#gpu-acceleration)
8. [Troubleshooting](#troubleshooting)

---

## Introduction

**Zom** is a compiler system with two main components:

1. **ADead-BIB** - A programming language that compiles directly to native x86-64 machine code
2. **Multi-Backend Runtime** - GPU acceleration via CUDA, ROCm, and Vulkan

### Key Features

- **Ultra-small binaries** (~1.5 KB for Hello World)
- **No runtime required** - Direct machine code execution
- **Dual syntax** - Write in Rust-style or Python-style
- **Full OOP** - Classes, inheritance, traits, interfaces
- **GPU support** - CUDA (NVIDIA), ROCm (AMD), Vulkan

---

## Installation

### Requirements

- **Rust** 1.70+ (install via [rustup](https://rustup.rs/))
- **Windows 10/11** or **Linux**
- **Optional**: NVIDIA GPU + CUDA for GPU acceleration

### Quick Install

```bash
# Clone repository
git clone https://github.com/ADeadBIB/Zom.git
cd Zom

# Build and install
cargo build --release
cargo install --path .

# Verify
adeadc --version
```

### Verify Installation

```bash
# Create a test file
echo 'println("Hello, Zom!")' > test.adB

# Run it
adeadc run test.adB
```

---

## ADead-BIB Language

### Hello World

```rust
// Method 1: Direct script (no main needed)
println("Hello, World!")

// Method 2: Rust-style
fn main() {
    println("Hello from Rust-style!")
}

// Method 3: Python-style
def main():
    println("Hello from Python-style!")
```

### Variables

```rust
// Immutable (default)
let x = 42
let name = "Zom"

// Mutable
let mut counter = 0

// Constants
const PI = 3
const MAX_SIZE = 1000
```

### Data Types

```rust
// Integers
let age = 25
let negative = -10
let big = 1_000_000  // Underscores for readability

// Strings with escape sequences
let greeting = "Hello\nWorld"  // Newline
let tabbed = "Col1\tCol2"      // Tab
let path = "C:\\Users\\Name"   // Backslash

// Booleans
let active = true
let done = false
```

### Functions

```rust
// Rust-style with types
fn add(a: i32, b: i32) -> i32 {
    return a + b
}

// Python-style
def multiply(x, y):
    return x * y

// Usage
let sum = add(10, 20)
let product = multiply(5, 6)
println(sum)      // 30
println(product)  // 30
```

### Control Flow

```rust
// If-else (Rust-style)
if age >= 18 {
    println("Adult")
} else {
    println("Minor")
}

// If-elif-else (Python-style)
if score >= 90:
    println("A")
elif score >= 80:
    println("B")
elif score >= 70:
    println("C")
else:
    println("F")

// While loop
let i = 0
while i < 5 {
    println(i)
    i = i + 1
}

// For loop (Python-style)
for i in range(5):
    println(i)
```

### Object-Oriented Programming

#### Structs (Rust-style)

```rust
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn new(x: i32, y: i32) -> Point {
        return Point { x: x, y: y }
    }
    
    fn distance(&self) -> i32 {
        return self.x + self.y
    }
    
    fn move_by(&mut self, dx: i32, dy: i32) {
        self.x = self.x + dx
        self.y = self.y + dy
    }
}

// Usage
let p = Point::new(10, 20)
println(p.distance())  // 30
```

#### Classes with Inheritance

```python
class Animal:
    name = ""
    age = 0
    
    def __init__(self, name, age):
        self.name = name
        self.age = age
    
    virtual def speak(self):
        println("...")
    
    def info(self):
        println(self.name)

class Dog extends Animal:
    breed = ""
    
    override def speak(self):
        println("Woof!")
    
    def fetch(self):
        println("Fetching...")

class Cat extends Animal:
    override def speak(self):
        println("Meow!")

// Usage
let dog = Dog("Rex", 3)
dog.speak()  // Woof!

let cat = Cat("Whiskers", 2)
cat.speak()  // Meow!
```

#### Traits and Interfaces

```rust
// Trait (Rust-style)
trait Drawable {
    fn draw(&self);
    fn get_color(&self) -> String;
}

// Interface (Python-style)
interface Movable:
    def move(self, x: i32, y: i32)
    def get_position(self)

// Implementation
impl Drawable for Sprite {
    fn draw(&self) {
        println("Drawing sprite...")
    }
    
    fn get_color(&self) -> String {
        return "red"
    }
}

// Class with multiple interfaces
class Sprite implements Drawable, Movable:
    x = 0
    y = 0
    
    def draw(self):
        println("Sprite on screen")
    
    def move(self, dx, dy):
        self.x = self.x + dx
        self.y = self.y + dy
```

---

## Zom Backends

### Available Backends

| Backend | Hardware | Status |
|---------|----------|--------|
| **CPU** | x86-64 | ✅ Full support |
| **CUDA** | NVIDIA GPU | ✅ Full support |
| **ROCm** | AMD GPU | ✅ HIP-CPU fallback |
| **Vulkan** | Any GPU | ✅ SPIR-V compute |

### Backend Selection

```bash
# Auto-select best backend
zom run matmul 1024

# Force specific backend
zom run matmul 1024 --cuda    # NVIDIA
zom run matmul 1024 --rocm    # AMD (or HIP-CPU)
zom run matmul 1024 --cpu     # CPU only
```

### ROCm/HIP-CPU Mode

If you don't have an AMD GPU, Zom automatically uses HIP-CPU:

```bash
# This works without AMD hardware
cargo run -p zom-amd --example demo_hip_cpu

# Output shows:
# Mode: HipCpu
# Device: AMD Ryzen 5 5600X (HIP-CPU)
# Compute Units: 12
```

---

## CLI Commands

### ADead-BIB Compiler (`adeadc`)

```bash
# Run program (compile + execute)
adeadc run file.adB

# Build executable
adeadc build file.adB
adeadc build file.adB -o output.exe

# Syntax check only
adeadc check file.adB

# Interactive REPL
adeadc play

# Ultra-compact binaries
adeadc tiny file.adB    # < 500 bytes
adeadc nano file.adB    # ~ 1 KB
adeadc micro file.adB   # < 256 bytes

# GPU detection
adeadc gpu
```

### Zom Runtime (`zom`)

```bash
# List backends
zom backends

# System status
zom status

# Run benchmarks
zom bench

# Run operations
zom run vectoradd 1000000
zom run matmul 1024 --cuda
zom run saxpy 10000000 --rocm
```

### Playground Commands

In `adeadc play` mode:

| Command | Shortcut | Description |
|---------|----------|-------------|
| `:help` | `:h` | Show help |
| `:run` | `:r` | Execute buffer |
| `:clear` | `:c` | Clear buffer |
| `:ast` | `:a` | Show AST |
| `:tokens` | `:t` | Show tokens |
| `:vars` | `:v` | Show variables |
| `:exit` | `:q` | Quit |

---

## Examples

### Basic Examples

Located in `/examples/`:

| File | Description |
|------|-------------|
| `hello.adB` | Hello World |
| `variables.adB` | Variables and types |
| `aritmetica.adB` | Arithmetic operations |
| `funciones.adB` | Functions |
| `objetos.adB` | Objects and classes |
| `herencia.adB` | Inheritance |
| `vectores.adB` | Vectors/arrays |

### Running Examples

```bash
# Run any example
adeadc run examples/hello.adB

# Build to executable
adeadc build examples/hello.adB -o hello.exe
./hello.exe
```

### Complete Example: Calculator

```rust
// calculator.adB

fn add(a: i32, b: i32) -> i32 {
    return a + b
}

fn subtract(a: i32, b: i32) -> i32 {
    return a - b
}

fn multiply(a: i32, b: i32) -> i32 {
    return a * b
}

fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        println("Error: Division by zero!")
        return 0
    }
    return a / b
}

fn main() {
    println("Calculator Demo")
    println("===============")
    
    let x = 20
    let y = 5
    
    println("x = 20, y = 5")
    println("x + y =")
    println(add(x, y))
    
    println("x - y =")
    println(subtract(x, y))
    
    println("x * y =")
    println(multiply(x, y))
    
    println("x / y =")
    println(divide(x, y))
}
```

---

## GPU Acceleration

### CUDA (NVIDIA)

```bash
# Detect NVIDIA GPU
adeadc gpu

# Run matrix multiplication on GPU
zom run matmul 2048 --cuda

# Generate SPIR-V shader
adeadc spirv matmul 1024
```

### ROCm (AMD)

```bash
# Run with ROCm (uses HIP-CPU if no AMD GPU)
zom run vectoradd 1000000 --rocm

# Run AMD benchmarks
cargo run -p zom-amd --example demo_hip_cpu
```

### Vulkan (Cross-platform)

```bash
# Initialize Vulkan
adeadc vulkan

# Run compute shader
zom run compute shader.spv
```

---

## Troubleshooting

### Common Issues

**1. "Command not found: adeadc"**
```bash
# Make sure cargo bin is in PATH
export PATH="$HOME/.cargo/bin:$PATH"

# Or reinstall
cargo install --path . --force
```

**2. "No GPU detected"**
```bash
# Check GPU
adeadc gpu

# If no GPU, use CPU backend
zom run matmul 1024 --cpu
```

**3. "ROCm not available"**
- This is normal if you don't have AMD GPU
- Zom automatically uses HIP-CPU fallback
- All ROCm features work, just on CPU

**4. Build errors**
```bash
# Clean and rebuild
cargo clean
cargo build --release
```

### Getting Help

- **GitHub Issues**: [github.com/ADeadBIB/Zom/issues](https://github.com/ADeadBIB/Zom/issues)
- **Email**: eddi.salazar.dev@gmail.com

---

## Quick Reference

### Syntax Cheat Sheet

```rust
// Variables
let x = 42              // Immutable
let mut y = 0           // Mutable
const PI = 3            // Constant

// Functions
fn name(arg: type) -> return_type { }
def name(arg):

// Control flow
if condition { } else { }
if condition:
while condition { }
for i in range(n):

// OOP
struct Name { field: type }
impl Name { fn method(&self) { } }
class Name:
class Child extends Parent:
trait Name { fn method(&self); }
```

### Binary Sizes

| Mode | Size | Command |
|------|------|---------|
| Standard | ~1.5 KB | `adeadc build` |
| Tiny | < 500 bytes | `adeadc tiny` |
| Nano | ~1 KB | `adeadc nano` |
| Micro | < 256 bytes | `adeadc micro` |

---

<div align="center">

**🧟 Zom - Zero Overhead Multi-backend**

*Write once, run everywhere... at the speed of assembly*

</div>
