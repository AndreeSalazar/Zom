# ROCm Integration for Zom

## Repositorios AMD Oficiales para Clonar

### Principal (HIP-CPU para desarrollo sin GPU AMD):
```bash
git clone https://github.com/ROCm/HIP-CPU.git
```

### Stack Completo ROCm:
```bash
git clone https://github.com/ROCm/ROCm.git
git clone https://github.com/ROCm/HIP.git
git clone https://github.com/ROCm/rocBLAS.git
git clone https://github.com/ROCm/MIOpen.git
```

## Estructura Esperada
```
external/rocm/
├── HIP-CPU/          # Runtime HIP para CPU (desarrollo)
├── HIP/              # Runtime HIP completo
├── rocBLAS/          # Álgebra lineal
└── MIOpen/           # Deep Learning
```

## Notas
- HIP-CPU permite desarrollar sin GPU AMD
- Compatible con Ryzen 5 5600X
- Licencia: MIT (HIP-CPU), otros componentes varían
