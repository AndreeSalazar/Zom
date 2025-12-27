# 🧟 Zom - Roadmap

> **Zero Overhead Multi-backend Compiler**

---

## Current Version: v2.0.0 (Zom)

### ✅ Completed

#### ADead-BIB Core
- [x] Rust + Python dual syntax
- [x] Direct x86-64 compilation
- [x] Ultra-small binaries (~1.5 KB)
- [x] Full OOP (classes, inheritance, traits)
- [x] Control flow (if/else, while, for)
- [x] Functions with types
- [x] Escape sequences (`\n`, `\t`, `\r`)
- [x] Interactive REPL (playground)
- [x] Windows PE support
- [x] Documentation (EN/ES)

#### Zom Multi-Backend
- [x] CPU backend (x86-64 native)
- [x] CUDA backend (NVIDIA GPUs)
- [x] ROCm backend (AMD GPUs)
- [x] Vulkan backend (SPIR-V)
- [x] Backend trait abstraction
- [x] Cost model scheduler

#### Zom-AMD Integration
- [x] HIP-CPU runtime (Ryzen optimized)
- [x] HIP-GPU runtime (ready for AMD GPUs)
- [x] IR → HIP → Binary pipeline
- [x] AMD GCN/RDNA opcodes
- [x] Auto-vectorization optimizer
- [x] ROCm-compatible benchmarks
- [x] HEX output generation

---

## v2.1.0 (Next)

### Language Features
- [ ] String operations (concat, slice, find)
- [ ] Arrays/vectors with methods
- [ ] Pattern matching (`match`)
- [ ] Error handling (`Result`, `Option`)
- [ ] Generics (`fn foo<T>(x: T)`)

### Backends
- [ ] Metal backend (Apple Silicon)
- [ ] DirectX 12 compute
- [ ] WebGPU backend
- [ ] ARM64 native support

### Optimizations
- [ ] LLVM IR generation (optional)
- [ ] Link-time optimization
- [ ] Profile-guided optimization
- [ ] Auto-parallelization

---

## v2.2.0 (Future)

### Advanced Features
- [ ] Async/await
- [ ] Coroutines
- [ ] Memory arenas
- [ ] FFI (C interop)
- [ ] WASM compilation

### Tooling
- [ ] Language server (LSP)
- [ ] VS Code extension
- [ ] Debugger integration
- [ ] Package manager

### Platform Support
- [ ] Linux ELF binaries
- [ ] macOS Mach-O binaries
- [ ] Cross-compilation
- [ ] Embedded targets (ARM Cortex)

---

## v3.0.0 (Vision)

### Self-Hosting
- [ ] Compiler written in ADead-BIB
- [ ] Bootstrap from Rust version
- [ ] Self-compiling toolchain

### Enterprise
- [ ] JIT compilation
- [ ] Hot code reloading
- [ ] Distributed compilation
- [ ] Cloud deployment tools

---

## Hardware Wishlist 🎁

> *For better testing and development*

| Hardware | Purpose | Status |
|----------|---------|--------|
| **AMD Radeon RX 7900** | Real HIP-GPU testing | 🙏 Waiting for AMD |
| **Apple M3 Mac** | Metal backend | 📋 Planned |
| **Raspberry Pi 5** | ARM testing | 📋 Planned |

*Dear AMD: The ROCm code is ready. Just saying.* 😉

---

## Contributing

1. Fork the repository
2. Create feature branch: `git checkout -b feature/amazing`
3. Commit changes: `git commit -m 'Add feature'`
4. Push: `git push origin feature/amazing`
5. Open Pull Request

### Priority Areas

| Priority | Area | Description |
|----------|------|-------------|
| 🔴 High | String ops | String manipulation |
| 🔴 High | Arrays | Vector operations |
| 🟡 Medium | Linux ELF | Linux binary support |
| 🟡 Medium | LSP | IDE integration |
| 🟢 Low | WASM | Web compilation |

---

## Version History

| Version | Date | Highlights |
|---------|------|------------|
| v2.0.0 | Dec 2024 | Zom multi-backend, AMD integration |
| v1.2.0 | Nov 2024 | Full OOP, traits |
| v1.0.0 | Oct 2024 | Stable release |
| v0.5.0 | Sep 2024 | Initial public release |

---

<div align="center">

*This roadmap evolves with the project. Suggestions welcome!*

**🧟 Zom - Dead simple, yet unstoppable**

</div>
