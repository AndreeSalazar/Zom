# Zom-AMD: ADead-BIB + ROCm Integration

## Objetivo
Compilación directa a **BINARIO + HEX** con soporte AMD total.

## Arquitectura
```
ADead-BIB (GPLv2)     →  Parser/AST/IR
         ↓
    Zom-AMD Core      →  Optimización + Codegen
         ↓
┌────────┴────────┐
│                 │
HIP-CPU           HIP-GPU (ROCm)
(Ryzen 5600X)     (RX 6000/7000)
         ↓
    BINARIO NATIVO (.exe/.elf)
```

## Modos de Operación

### 1. HIP-CPU (Tu caso actual - Ryzen 5 5600X)
- Ejecuta kernels HIP en CPU usando threads
- Sin GPU AMD requerida
- Perfecto para desarrollo y testing

### 2. HIP-GPU (Cuando tengas GPU AMD)
- Ejecución nativa en GPU AMD
- ROCm runtime completo
- Máximo rendimiento

## Estructura
```
zom-amd/
├── core/           # Integración ADead-BIB ↔ HIP
├── codegen/        # Generación binario/HEX directo
├── hip-cpu/        # Capa HIP-CPU para Ryzen
├── hip-gpu/        # Capa HIP-GPU para Radeon
└── runtime/        # Runtime unificado
```

## Licencias
- ADead-BIB Core: GPLv2
- Zom-AMD: Apache 2.0
- HIP-CPU (AMD): MIT
- ROCm (AMD): MIT/Apache 2.0
