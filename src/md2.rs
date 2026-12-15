//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `md2`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type BYTE = u8;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct MD2_CTX {
    pub data: [u8; 16],
    pub state: [u8; 48],
    pub checksum: [u8; 16],
    pub len: i32,
}

impl Default for MD2_CTX {
    fn default() -> Self {
        Self {
            data: [0; 16],
            state: [0; 48],
            checksum: [0; 16],
            len: 0,
        }
    }
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const s: [u8; 256] = [
	41, 46, 67, 201, 162, 216, 124, 1, 61, 54, 84, 161, 236, 240, 6,
	19, 98, 167, 5, 243, 192, 199, 115, 140, 152, 147, 43, 217, 188,
	76, 130, 202, 30, 155, 87, 60, 253, 212, 224, 22, 103, 66, 111, 24,
	138, 23, 229, 18, 190, 78, 196, 214, 218, 158, 222, 73, 160, 251,
	245, 142, 187, 47, 238, 122, 169, 104, 121, 145, 21, 178, 7, 63,
	148, 194, 16, 137, 11, 34, 95, 33, 128, 127, 93, 154, 90, 144, 50,
	39, 53, 62, 204, 231, 191, 247, 151, 3, 255, 25, 48, 179, 72, 165,
	181, 209, 215, 94, 146, 42, 172, 86, 170, 198, 79, 184, 56, 210,
	150, 164, 125, 182, 118, 252, 107, 226, 156, 116, 4, 241, 69, 157,
	112, 89, 100, 113, 135, 32, 134, 91, 207, 101, 230, 45, 168, 2, 27,
	96, 37, 173, 174, 176, 185, 246, 28, 70, 97, 105, 52, 64, 126, 15,
	85, 71, 163, 35, 221, 81, 175, 58, 195, 92, 249, 206, 186, 197,
	234, 38, 44, 83, 13, 110, 133, 40, 132, 9, 211, 223, 205, 244, 65,
	129, 77, 82, 106, 220, 55, 200, 108, 193, 171, 250, 36, 225, 123,
	8, 12, 189, 177, 74, 120, 136, 149, 139, 227, 99, 232, 109, 233,
	203, 213, 254, 59, 0, 29, 57, 242, 239, 183, 14, 102, 88, 208, 228,
	166, 119, 114, 248, 235, 117, 75, 10, 49, 68, 80, 180, 143, 237,
	31, 26, 219, 153, 141, 51, 159, 17, 131, 20
];

    pub fn md2_transform_safe(ctx: &mut MD2_CTX, data: &mut [u8]) {
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut t: i32 = 0;
        j = 0;
        while (j < 16) {
            ctx.state[((j + 16)) as usize] = data[(j) as usize];
            ctx.state[((j + 32)) as usize] = ((((((ctx.state[((j + 16)) as usize]) as i32) ^ ((ctx.state[(j) as usize]) as i32)))) as u8);
            j += 1;
        }
        t = 0;
        j = 0;
        while (j < 18) {
            k = 0;
            while (k < 48) {
                ctx.state[(k) as usize] ^= s[(t) as usize];
                t = ((ctx.state[(k) as usize]) as i32);
                k += 1;
            }
            t = (((t + j)) & 0xFF);
            j += 1;
        }
        t = ((ctx.checksum[(15) as usize]) as i32);
        j = 0;
        while (j < 16) {
            ctx.checksum[(j) as usize] ^= s[((((data[(j) as usize]) as i32) ^ t)) as usize];
            t = ((ctx.checksum[(j) as usize]) as i32);
            j += 1;
        }
    }

    pub fn md2_init_safe(ctx: &mut MD2_CTX) {
        let mut i: i32 = 0;
        i = 0;
        while (i < 48) {
            ctx.state[(i) as usize] = ((0) as u8);
            i += 1;
        }
        i = 0;
        while (i < 16) {
            ctx.checksum[(i) as usize] = ((0) as u8);
            i += 1;
        }
        ctx.len = 0;
    }

    pub fn md2_update_safe(ctx: &mut MD2_CTX, data: &[u8], mut len: usize) {
        let mut i: usize = ((0) as usize);
        i = ((0) as usize);
        while (i < len) {
            ctx.data[(ctx.len) as usize] = data[i];
            ctx.len += 1;
            if (ctx.len == 16) {
                md2_transform_safe(ctx, &mut { let _tmp = ctx.data; _tmp });
                ctx.len = 0;
            }
            i = (i).wrapping_add(1);
        }
    }

    pub fn md2_final_safe(ctx: &mut MD2_CTX, hash: &mut [u8]) {
        let mut to_pad: i32 = 0;
        to_pad = (16 - ctx.len);
        while (ctx.len < 16) {
            ctx.data[(ctx.len) as usize] = ((to_pad) as u8);
            ctx.len += 1;
        }
        md2_transform_safe(ctx, &mut { let _tmp = ctx.data; _tmp });
        md2_transform_safe(ctx, &mut { let _tmp = ctx.checksum; _tmp });
        hash[..((16) as usize)].copy_from_slice(&ctx.state[..((16) as usize)]);
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn md2_transform(ctx: *mut MD2_CTX, data: *mut u8) {
    let ctx_ref = unsafe { &mut *ctx };
    let data_slice = unsafe { core::slice::from_raw_parts_mut(data, 3usize) };
    safe_core::md2_transform_safe(ctx_ref, data_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn md2_init(ctx: *mut MD2_CTX) {
    let ctx_ref = unsafe { &mut *ctx };
    safe_core::md2_init_safe(ctx_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn md2_update(ctx: *mut MD2_CTX, data: *const u8, len: usize) {
    let ctx_ref = unsafe { &mut *ctx };
    let data_slice = unsafe { core::slice::from_raw_parts(data, 3usize) };
    safe_core::md2_update_safe(ctx_ref, data_slice, len)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn md2_final(ctx: *mut MD2_CTX, hash: *mut u8) {
    let ctx_ref = unsafe { &mut *ctx };
    let hash_slice = unsafe { core::slice::from_raw_parts_mut(hash, 3usize) };
    safe_core::md2_final_safe(ctx_ref, hash_slice)
}

