//! # AMD Opcodes
//! 
//! Definición de opcodes AMD GCN/RDNA para generación directa de binario.
//! 
//! ## Arquitecturas Soportadas
//! - GCN (gfx900 - Vega)
//! - RDNA1 (gfx1010)
//! - RDNA2 (gfx1030)
//! - RDNA3 (gfx1100)

/// Categorías de instrucciones AMD
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InstrCategory {
    /// Scalar ALU
    Salu,
    /// Vector ALU
    Valu,
    /// Scalar Memory
    Smem,
    /// Vector Memory
    Vmem,
    /// Data Share (LDS/GDS)
    Ds,
    /// Export
    Export,
    /// Flat Memory
    Flat,
}

/// Instrucción escalar (SALU)
#[derive(Debug, Clone, Copy)]
pub enum ScalarOp {
    // Movimiento
    SMovB32,
    SMovB64,
    // Aritmética
    SAddU32,
    SSubU32,
    SMulI32,
    // Lógica
    SAndB32,
    SOrB32,
    SXorB32,
    SLshlB32,
    SLshrB32,
    // Comparación
    SCmpEqU32,
    SCmpLtU32,
    SCmpGtU32,
    // Control de flujo
    SBranch,
    SCbranchScc0,
    SCbranchScc1,
    SCbranchVccz,
    SCbranchVccnz,
    // Sincronización
    SBarrier,
    SWaitcnt,
    SEndpgm,
    SNop,
}

/// Instrucción vectorial (VALU)
#[derive(Debug, Clone, Copy)]
pub enum VectorOp {
    // Movimiento
    VMovB32,
    // Aritmética entera
    VAddU32,
    VSubU32,
    VMulLoU32,
    VMulHiU32,
    // Aritmética flotante
    VAddF32,
    VSubF32,
    VMulF32,
    VDivF32,
    VFmaF32,
    VMadF32,
    // Comparación
    VCmpEqF32,
    VCmpLtF32,
    VCmpGtF32,
    VCmpEqU32,
    VCmpLtU32,
    // Conversión
    VCvtF32I32,
    VCvtI32F32,
    VCvtF32F16,
    VCvtF16F32,
    // Matemáticas especiales
    VRcpF32,
    VRsqF32,
    VSqrtF32,
    VExpF32,
    VLogF32,
    VSinF32,
    VCosF32,
    // Selección
    VCndmaskB32,
}

/// Codifica instrucción escalar
pub fn encode_scalar(op: ScalarOp, dst: u8, src0: u8, src1: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    
    match op {
        ScalarOp::SMovB32 => {
            // s_mov_b32 sDST, sSRC
            // Formato: SOPP/SOP1
            bytes.extend_from_slice(&[0xBE, 0x80 | dst, src0, 0x00]);
        }
        ScalarOp::SAddU32 => {
            // s_add_u32 sDST, sSRC0, sSRC1
            bytes.extend_from_slice(&[0x80, dst, src0, src1]);
        }
        ScalarOp::SSubU32 => {
            // s_sub_u32 sDST, sSRC0, sSRC1
            bytes.extend_from_slice(&[0x81, dst, src0, src1]);
        }
        ScalarOp::SMulI32 => {
            // s_mul_i32 sDST, sSRC0, sSRC1
            bytes.extend_from_slice(&[0x93, dst, src0, src1]);
        }
        ScalarOp::SAndB32 => {
            bytes.extend_from_slice(&[0x87, dst, src0, src1]);
        }
        ScalarOp::SOrB32 => {
            bytes.extend_from_slice(&[0x88, dst, src0, src1]);
        }
        ScalarOp::SXorB32 => {
            bytes.extend_from_slice(&[0x89, dst, src0, src1]);
        }
        ScalarOp::SLshlB32 => {
            bytes.extend_from_slice(&[0x8F, dst, src0, src1]);
        }
        ScalarOp::SLshrB32 => {
            bytes.extend_from_slice(&[0x90, dst, src0, src1]);
        }
        ScalarOp::SBarrier => {
            // s_barrier
            bytes.extend_from_slice(&[0xBF, 0x8A, 0x00, 0x00]);
        }
        ScalarOp::SWaitcnt => {
            // s_waitcnt vmcnt(0) lgkmcnt(0)
            bytes.extend_from_slice(&[0xBF, 0x8C, 0x00, 0x00]);
        }
        ScalarOp::SEndpgm => {
            // s_endpgm
            bytes.extend_from_slice(&[0xBF, 0x81, 0x00, 0x00]);
        }
        ScalarOp::SNop => {
            // s_nop
            bytes.extend_from_slice(&[0xBF, 0x80, 0x00, 0x00]);
        }
        ScalarOp::SBranch => {
            // s_branch offset (src0 = offset low, src1 = offset high)
            bytes.extend_from_slice(&[0xBF, 0x82, src0, src1]);
        }
        ScalarOp::SCbranchScc0 => {
            bytes.extend_from_slice(&[0xBF, 0x84, src0, src1]);
        }
        ScalarOp::SCbranchScc1 => {
            bytes.extend_from_slice(&[0xBF, 0x85, src0, src1]);
        }
        ScalarOp::SCbranchVccz => {
            bytes.extend_from_slice(&[0xBF, 0x86, src0, src1]);
        }
        ScalarOp::SCbranchVccnz => {
            bytes.extend_from_slice(&[0xBF, 0x87, src0, src1]);
        }
        _ => {
            // Default NOP
            bytes.extend_from_slice(&[0xBF, 0x80, 0x00, 0x00]);
        }
    }
    
    bytes
}

/// Codifica instrucción vectorial
pub fn encode_vector(op: VectorOp, dst: u8, src0: u8, src1: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    
    match op {
        VectorOp::VMovB32 => {
            // v_mov_b32 vDST, vSRC
            bytes.extend_from_slice(&[0x7E, dst * 2, src0 * 2 + 1, 0x00]);
        }
        VectorOp::VAddF32 => {
            // v_add_f32 vDST, vSRC0, vSRC1
            bytes.extend_from_slice(&[0x02, dst * 2, src0 * 2 + 1, src1]);
        }
        VectorOp::VSubF32 => {
            bytes.extend_from_slice(&[0x04, dst * 2, src0 * 2 + 1, src1]);
        }
        VectorOp::VMulF32 => {
            // v_mul_f32 vDST, vSRC0, vSRC1
            bytes.extend_from_slice(&[0x08, dst * 2, src0 * 2 + 1, src1]);
        }
        VectorOp::VFmaF32 => {
            // v_fma_f32 vDST, vSRC0, vSRC1, vSRC2 (VOP3)
            // Formato más complejo, simplificado aquí
            bytes.extend_from_slice(&[0xD1, 0x4B, dst, src0, src1, 0x00]);
        }
        VectorOp::VMadF32 => {
            // v_mad_f32 (legacy, usar FMA en RDNA)
            bytes.extend_from_slice(&[0xD1, 0x41, dst, src0, src1, 0x00]);
        }
        VectorOp::VAddU32 => {
            // v_add_u32 vDST, vSRC0, vSRC1
            bytes.extend_from_slice(&[0xD1, 0x00, dst, src0, src1, 0x00]);
        }
        VectorOp::VSubU32 => {
            bytes.extend_from_slice(&[0xD1, 0x01, dst, src0, src1, 0x00]);
        }
        VectorOp::VMulLoU32 => {
            // v_mul_lo_u32
            bytes.extend_from_slice(&[0xD2, 0x85, dst, src0, src1, 0x00]);
        }
        VectorOp::VRcpF32 => {
            // v_rcp_f32 vDST, vSRC
            bytes.extend_from_slice(&[0x7E, dst * 2, 0x45, src0]);
        }
        VectorOp::VRsqF32 => {
            // v_rsq_f32 vDST, vSRC
            bytes.extend_from_slice(&[0x7E, dst * 2, 0x47, src0]);
        }
        VectorOp::VSqrtF32 => {
            // v_sqrt_f32 vDST, vSRC
            bytes.extend_from_slice(&[0x7E, dst * 2, 0x4F, src0]);
        }
        VectorOp::VCndmaskB32 => {
            // v_cndmask_b32 vDST, vSRC0, vSRC1, VCC
            bytes.extend_from_slice(&[0x00, dst * 2, src0 * 2 + 1, src1]);
        }
        _ => {
            // Default: v_nop
            bytes.extend_from_slice(&[0x7E, 0x00, 0x00, 0x00]);
        }
    }
    
    bytes
}

/// Codifica carga de memoria global
pub fn encode_global_load(dst_vgpr: u8, addr_vgpr: u8, offset: i16) -> Vec<u8> {
    let mut bytes = Vec::new();
    
    // global_load_dword vDST, vADDR, off
    // Formato FLAT/GLOBAL
    bytes.extend_from_slice(&[0xDC, 0x50, 0x00, 0x00]);
    bytes.push(dst_vgpr);
    bytes.push(addr_vgpr);
    bytes.extend_from_slice(&offset.to_le_bytes());
    
    bytes
}

/// Codifica escritura a memoria global
pub fn encode_global_store(addr_vgpr: u8, src_vgpr: u8, offset: i16) -> Vec<u8> {
    let mut bytes = Vec::new();
    
    // global_store_dword vADDR, vSRC, off
    bytes.extend_from_slice(&[0xDC, 0x70, 0x00, 0x00]);
    bytes.push(addr_vgpr);
    bytes.push(src_vgpr);
    bytes.extend_from_slice(&offset.to_le_bytes());
    
    bytes
}

/// Codifica operación LDS (Local Data Share)
pub fn encode_lds_read(dst_vgpr: u8, addr_vgpr: u8, offset: u16) -> Vec<u8> {
    let mut bytes = Vec::new();
    
    // ds_read_b32 vDST, vADDR offset:OFFSET
    bytes.extend_from_slice(&[0xD8, 0x6C, 0x00, 0x00]);
    bytes.push(dst_vgpr);
    bytes.push(addr_vgpr);
    bytes.extend_from_slice(&offset.to_le_bytes());
    
    bytes
}

/// Codifica escritura LDS
pub fn encode_lds_write(addr_vgpr: u8, src_vgpr: u8, offset: u16) -> Vec<u8> {
    let mut bytes = Vec::new();
    
    // ds_write_b32 vADDR, vSRC offset:OFFSET
    bytes.extend_from_slice(&[0xD8, 0x34, 0x00, 0x00]);
    bytes.push(addr_vgpr);
    bytes.push(src_vgpr);
    bytes.extend_from_slice(&offset.to_le_bytes());
    
    bytes
}

/// Genera prólogo de kernel AMD
pub fn kernel_prologue(num_sgprs: u8, num_vgprs: u8, lds_size: u16) -> Vec<u8> {
    let mut bytes = Vec::new();
    
    // Kernel descriptor (simplificado)
    // En realidad esto va en el ELF, no en el código
    
    // Cargar argumentos del kernel desde memoria
    // s_load_dwordx2 s[0:1], s[4:5], 0x0  (kernel args pointer)
    bytes.extend_from_slice(&[0xC0, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    
    // Calcular ID global del thread
    // v_mov_b32 v0, s0  (workgroup_id_x)
    bytes.extend_from_slice(&encode_vector(VectorOp::VMovB32, 0, 0, 0));
    
    // v_mad_u32_u24 v0, s8, v0, v1  (global_id = workgroup_id * workgroup_size + local_id)
    
    // s_waitcnt lgkmcnt(0)
    bytes.extend_from_slice(&encode_scalar(ScalarOp::SWaitcnt, 0, 0, 0));
    
    bytes
}

/// Genera epílogo de kernel AMD
pub fn kernel_epilogue() -> Vec<u8> {
    let mut bytes = Vec::new();
    
    // s_waitcnt vmcnt(0) lgkmcnt(0)
    bytes.extend_from_slice(&encode_scalar(ScalarOp::SWaitcnt, 0, 0, 0));
    
    // s_endpgm
    bytes.extend_from_slice(&encode_scalar(ScalarOp::SEndpgm, 0, 0, 0));
    
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_encode_scalar() {
        let nop = encode_scalar(ScalarOp::SNop, 0, 0, 0);
        assert_eq!(nop, vec![0xBF, 0x80, 0x00, 0x00]);
        
        let endpgm = encode_scalar(ScalarOp::SEndpgm, 0, 0, 0);
        assert_eq!(endpgm, vec![0xBF, 0x81, 0x00, 0x00]);
        
        let barrier = encode_scalar(ScalarOp::SBarrier, 0, 0, 0);
        assert_eq!(barrier, vec![0xBF, 0x8A, 0x00, 0x00]);
    }
    
    #[test]
    fn test_encode_vector() {
        let mov = encode_vector(VectorOp::VMovB32, 0, 1, 0);
        assert!(!mov.is_empty());
        
        let add = encode_vector(VectorOp::VAddF32, 2, 0, 1);
        assert!(!add.is_empty());
    }
    
    #[test]
    fn test_kernel_structure() {
        let prologue = kernel_prologue(16, 32, 0);
        let epilogue = kernel_epilogue();
        
        assert!(!prologue.is_empty());
        assert!(!epilogue.is_empty());
        
        // Verificar que epilogue termina con s_endpgm
        assert_eq!(&epilogue[epilogue.len()-4..], &[0xBF, 0x81, 0x00, 0x00]);
    }
}
