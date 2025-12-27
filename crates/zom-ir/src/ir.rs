//! # IR - Representación Intermedia
//! 
//! IR agnóstico al backend para operaciones matemáticas.

/// Operación IR
#[derive(Debug, Clone)]
pub enum IrOp {
    /// Carga de memoria
    Load { dst: u32, addr: u64 },
    /// Almacenamiento en memoria
    Store { src: u32, addr: u64 },
    /// Suma de vectores
    VecAdd { dst: u32, a: u32, b: u32, len: usize },
    /// Multiplicación de matrices
    MatMul { dst: u32, a: u32, b: u32, m: usize, n: usize, k: usize },
    /// SAXPY
    Saxpy { y: u32, x: u32, alpha: f32, len: usize },
    /// Reducción
    Reduce { dst: u32, src: u32, len: usize },
    /// Sincronización
    Sync,
    /// Retorno
    Return,
}

/// Programa IR
#[derive(Debug, Clone, Default)]
pub struct IrProgram {
    pub ops: Vec<IrOp>,
    pub name: String,
}

impl IrProgram {
    pub fn new(name: &str) -> Self {
        Self {
            ops: Vec::new(),
            name: name.to_string(),
        }
    }
    
    pub fn push(&mut self, op: IrOp) {
        self.ops.push(op);
    }
}
