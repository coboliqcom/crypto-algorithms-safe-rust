//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `aes`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type BYTE = u8;
pub type WORD = u32;

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;
    #[allow(unused_imports)]
    use crate::des::safe_core::f_safe as f;
    #[allow(unused_imports)]
    use crate::des::safe_core::f_safe;

    pub const aes_sbox: [[u8; 16]; 16] = [
	[0x63,0x7C,0x77,0x7B,0xF2,0x6B,0x6F,0xC5,0x30,0x01,0x67,0x2B,0xFE,0xD7,0xAB,0x76],
	[0xCA,0x82,0xC9,0x7D,0xFA,0x59,0x47,0xF0,0xAD,0xD4,0xA2,0xAF,0x9C,0xA4,0x72,0xC0],
	[0xB7,0xFD,0x93,0x26,0x36,0x3F,0xF7,0xCC,0x34,0xA5,0xE5,0xF1,0x71,0xD8,0x31,0x15],
	[0x04,0xC7,0x23,0xC3,0x18,0x96,0x05,0x9A,0x07,0x12,0x80,0xE2,0xEB,0x27,0xB2,0x75],
	[0x09,0x83,0x2C,0x1A,0x1B,0x6E,0x5A,0xA0,0x52,0x3B,0xD6,0xB3,0x29,0xE3,0x2F,0x84],
	[0x53,0xD1,0x00,0xED,0x20,0xFC,0xB1,0x5B,0x6A,0xCB,0xBE,0x39,0x4A,0x4C,0x58,0xCF],
	[0xD0,0xEF,0xAA,0xFB,0x43,0x4D,0x33,0x85,0x45,0xF9,0x02,0x7F,0x50,0x3C,0x9F,0xA8],
	[0x51,0xA3,0x40,0x8F,0x92,0x9D,0x38,0xF5,0xBC,0xB6,0xDA,0x21,0x10,0xFF,0xF3,0xD2],
	[0xCD,0x0C,0x13,0xEC,0x5F,0x97,0x44,0x17,0xC4,0xA7,0x7E,0x3D,0x64,0x5D,0x19,0x73],
	[0x60,0x81,0x4F,0xDC,0x22,0x2A,0x90,0x88,0x46,0xEE,0xB8,0x14,0xDE,0x5E,0x0B,0xDB],
	[0xE0,0x32,0x3A,0x0A,0x49,0x06,0x24,0x5C,0xC2,0xD3,0xAC,0x62,0x91,0x95,0xE4,0x79],
	[0xE7,0xC8,0x37,0x6D,0x8D,0xD5,0x4E,0xA9,0x6C,0x56,0xF4,0xEA,0x65,0x7A,0xAE,0x08],
	[0xBA,0x78,0x25,0x2E,0x1C,0xA6,0xB4,0xC6,0xE8,0xDD,0x74,0x1F,0x4B,0xBD,0x8B,0x8A],
	[0x70,0x3E,0xB5,0x66,0x48,0x03,0xF6,0x0E,0x61,0x35,0x57,0xB9,0x86,0xC1,0x1D,0x9E],
	[0xE1,0xF8,0x98,0x11,0x69,0xD9,0x8E,0x94,0x9B,0x1E,0x87,0xE9,0xCE,0x55,0x28,0xDF],
	[0x8C,0xA1,0x89,0x0D,0xBF,0xE6,0x42,0x68,0x41,0x99,0x2D,0x0F,0xB0,0x54,0xBB,0x16]
];

    pub const aes_invsbox: [[u8; 16]; 16] = [
	[0x52,0x09,0x6A,0xD5,0x30,0x36,0xA5,0x38,0xBF,0x40,0xA3,0x9E,0x81,0xF3,0xD7,0xFB],
	[0x7C,0xE3,0x39,0x82,0x9B,0x2F,0xFF,0x87,0x34,0x8E,0x43,0x44,0xC4,0xDE,0xE9,0xCB],
	[0x54,0x7B,0x94,0x32,0xA6,0xC2,0x23,0x3D,0xEE,0x4C,0x95,0x0B,0x42,0xFA,0xC3,0x4E],
	[0x08,0x2E,0xA1,0x66,0x28,0xD9,0x24,0xB2,0x76,0x5B,0xA2,0x49,0x6D,0x8B,0xD1,0x25],
	[0x72,0xF8,0xF6,0x64,0x86,0x68,0x98,0x16,0xD4,0xA4,0x5C,0xCC,0x5D,0x65,0xB6,0x92],
	[0x6C,0x70,0x48,0x50,0xFD,0xED,0xB9,0xDA,0x5E,0x15,0x46,0x57,0xA7,0x8D,0x9D,0x84],
	[0x90,0xD8,0xAB,0x00,0x8C,0xBC,0xD3,0x0A,0xF7,0xE4,0x58,0x05,0xB8,0xB3,0x45,0x06],
	[0xD0,0x2C,0x1E,0x8F,0xCA,0x3F,0x0F,0x02,0xC1,0xAF,0xBD,0x03,0x01,0x13,0x8A,0x6B],
	[0x3A,0x91,0x11,0x41,0x4F,0x67,0xDC,0xEA,0x97,0xF2,0xCF,0xCE,0xF0,0xB4,0xE6,0x73],
	[0x96,0xAC,0x74,0x22,0xE7,0xAD,0x35,0x85,0xE2,0xF9,0x37,0xE8,0x1C,0x75,0xDF,0x6E],
	[0x47,0xF1,0x1A,0x71,0x1D,0x29,0xC5,0x89,0x6F,0xB7,0x62,0x0E,0xAA,0x18,0xBE,0x1B],
	[0xFC,0x56,0x3E,0x4B,0xC6,0xD2,0x79,0x20,0x9A,0xDB,0xC0,0xFE,0x78,0xCD,0x5A,0xF4],
	[0x1F,0xDD,0xA8,0x33,0x88,0x07,0xC7,0x31,0xB1,0x12,0x10,0x59,0x27,0x80,0xEC,0x5F],
	[0x60,0x51,0x7F,0xA9,0x19,0xB5,0x4A,0x0D,0x2D,0xE5,0x7A,0x9F,0x93,0xC9,0x9C,0xEF],
	[0xA0,0xE0,0x3B,0x4D,0xAE,0x2A,0xF5,0xB0,0xC8,0xEB,0xBB,0x3C,0x83,0x53,0x99,0x61],
	[0x17,0x2B,0x04,0x7E,0xBA,0x77,0xD6,0x26,0xE1,0x69,0x14,0x63,0x55,0x21,0x0C,0x7D]
];

    pub const gf_mul: [[u8; 6]; 256] = [
	[0x00,0x00,0x00,0x00,0x00,0x00],[0x02,0x03,0x09,0x0b,0x0d,0x0e],
	[0x04,0x06,0x12,0x16,0x1a,0x1c],[0x06,0x05,0x1b,0x1d,0x17,0x12],
	[0x08,0x0c,0x24,0x2c,0x34,0x38],[0x0a,0x0f,0x2d,0x27,0x39,0x36],
	[0x0c,0x0a,0x36,0x3a,0x2e,0x24],[0x0e,0x09,0x3f,0x31,0x23,0x2a],
	[0x10,0x18,0x48,0x58,0x68,0x70],[0x12,0x1b,0x41,0x53,0x65,0x7e],
	[0x14,0x1e,0x5a,0x4e,0x72,0x6c],[0x16,0x1d,0x53,0x45,0x7f,0x62],
	[0x18,0x14,0x6c,0x74,0x5c,0x48],[0x1a,0x17,0x65,0x7f,0x51,0x46],
	[0x1c,0x12,0x7e,0x62,0x46,0x54],[0x1e,0x11,0x77,0x69,0x4b,0x5a],
	[0x20,0x30,0x90,0xb0,0xd0,0xe0],[0x22,0x33,0x99,0xbb,0xdd,0xee],
	[0x24,0x36,0x82,0xa6,0xca,0xfc],[0x26,0x35,0x8b,0xad,0xc7,0xf2],
	[0x28,0x3c,0xb4,0x9c,0xe4,0xd8],[0x2a,0x3f,0xbd,0x97,0xe9,0xd6],
	[0x2c,0x3a,0xa6,0x8a,0xfe,0xc4],[0x2e,0x39,0xaf,0x81,0xf3,0xca],
	[0x30,0x28,0xd8,0xe8,0xb8,0x90],[0x32,0x2b,0xd1,0xe3,0xb5,0x9e],
	[0x34,0x2e,0xca,0xfe,0xa2,0x8c],[0x36,0x2d,0xc3,0xf5,0xaf,0x82],
	[0x38,0x24,0xfc,0xc4,0x8c,0xa8],[0x3a,0x27,0xf5,0xcf,0x81,0xa6],
	[0x3c,0x22,0xee,0xd2,0x96,0xb4],[0x3e,0x21,0xe7,0xd9,0x9b,0xba],
	[0x40,0x60,0x3b,0x7b,0xbb,0xdb],[0x42,0x63,0x32,0x70,0xb6,0xd5],
	[0x44,0x66,0x29,0x6d,0xa1,0xc7],[0x46,0x65,0x20,0x66,0xac,0xc9],
	[0x48,0x6c,0x1f,0x57,0x8f,0xe3],[0x4a,0x6f,0x16,0x5c,0x82,0xed],
	[0x4c,0x6a,0x0d,0x41,0x95,0xff],[0x4e,0x69,0x04,0x4a,0x98,0xf1],
	[0x50,0x78,0x73,0x23,0xd3,0xab],[0x52,0x7b,0x7a,0x28,0xde,0xa5],
	[0x54,0x7e,0x61,0x35,0xc9,0xb7],[0x56,0x7d,0x68,0x3e,0xc4,0xb9],
	[0x58,0x74,0x57,0x0f,0xe7,0x93],[0x5a,0x77,0x5e,0x04,0xea,0x9d],
	[0x5c,0x72,0x45,0x19,0xfd,0x8f],[0x5e,0x71,0x4c,0x12,0xf0,0x81],
	[0x60,0x50,0xab,0xcb,0x6b,0x3b],[0x62,0x53,0xa2,0xc0,0x66,0x35],
	[0x64,0x56,0xb9,0xdd,0x71,0x27],[0x66,0x55,0xb0,0xd6,0x7c,0x29],
	[0x68,0x5c,0x8f,0xe7,0x5f,0x03],[0x6a,0x5f,0x86,0xec,0x52,0x0d],
	[0x6c,0x5a,0x9d,0xf1,0x45,0x1f],[0x6e,0x59,0x94,0xfa,0x48,0x11],
	[0x70,0x48,0xe3,0x93,0x03,0x4b],[0x72,0x4b,0xea,0x98,0x0e,0x45],
	[0x74,0x4e,0xf1,0x85,0x19,0x57],[0x76,0x4d,0xf8,0x8e,0x14,0x59],
	[0x78,0x44,0xc7,0xbf,0x37,0x73],[0x7a,0x47,0xce,0xb4,0x3a,0x7d],
	[0x7c,0x42,0xd5,0xa9,0x2d,0x6f],[0x7e,0x41,0xdc,0xa2,0x20,0x61],
	[0x80,0xc0,0x76,0xf6,0x6d,0xad],[0x82,0xc3,0x7f,0xfd,0x60,0xa3],
	[0x84,0xc6,0x64,0xe0,0x77,0xb1],[0x86,0xc5,0x6d,0xeb,0x7a,0xbf],
	[0x88,0xcc,0x52,0xda,0x59,0x95],[0x8a,0xcf,0x5b,0xd1,0x54,0x9b],
	[0x8c,0xca,0x40,0xcc,0x43,0x89],[0x8e,0xc9,0x49,0xc7,0x4e,0x87],
	[0x90,0xd8,0x3e,0xae,0x05,0xdd],[0x92,0xdb,0x37,0xa5,0x08,0xd3],
	[0x94,0xde,0x2c,0xb8,0x1f,0xc1],[0x96,0xdd,0x25,0xb3,0x12,0xcf],
	[0x98,0xd4,0x1a,0x82,0x31,0xe5],[0x9a,0xd7,0x13,0x89,0x3c,0xeb],
	[0x9c,0xd2,0x08,0x94,0x2b,0xf9],[0x9e,0xd1,0x01,0x9f,0x26,0xf7],
	[0xa0,0xf0,0xe6,0x46,0xbd,0x4d],[0xa2,0xf3,0xef,0x4d,0xb0,0x43],
	[0xa4,0xf6,0xf4,0x50,0xa7,0x51],[0xa6,0xf5,0xfd,0x5b,0xaa,0x5f],
	[0xa8,0xfc,0xc2,0x6a,0x89,0x75],[0xaa,0xff,0xcb,0x61,0x84,0x7b],
	[0xac,0xfa,0xd0,0x7c,0x93,0x69],[0xae,0xf9,0xd9,0x77,0x9e,0x67],
	[0xb0,0xe8,0xae,0x1e,0xd5,0x3d],[0xb2,0xeb,0xa7,0x15,0xd8,0x33],
	[0xb4,0xee,0xbc,0x08,0xcf,0x21],[0xb6,0xed,0xb5,0x03,0xc2,0x2f],
	[0xb8,0xe4,0x8a,0x32,0xe1,0x05],[0xba,0xe7,0x83,0x39,0xec,0x0b],
	[0xbc,0xe2,0x98,0x24,0xfb,0x19],[0xbe,0xe1,0x91,0x2f,0xf6,0x17],
	[0xc0,0xa0,0x4d,0x8d,0xd6,0x76],[0xc2,0xa3,0x44,0x86,0xdb,0x78],
	[0xc4,0xa6,0x5f,0x9b,0xcc,0x6a],[0xc6,0xa5,0x56,0x90,0xc1,0x64],
	[0xc8,0xac,0x69,0xa1,0xe2,0x4e],[0xca,0xaf,0x60,0xaa,0xef,0x40],
	[0xcc,0xaa,0x7b,0xb7,0xf8,0x52],[0xce,0xa9,0x72,0xbc,0xf5,0x5c],
	[0xd0,0xb8,0x05,0xd5,0xbe,0x06],[0xd2,0xbb,0x0c,0xde,0xb3,0x08],
	[0xd4,0xbe,0x17,0xc3,0xa4,0x1a],[0xd6,0xbd,0x1e,0xc8,0xa9,0x14],
	[0xd8,0xb4,0x21,0xf9,0x8a,0x3e],[0xda,0xb7,0x28,0xf2,0x87,0x30],
	[0xdc,0xb2,0x33,0xef,0x90,0x22],[0xde,0xb1,0x3a,0xe4,0x9d,0x2c],
	[0xe0,0x90,0xdd,0x3d,0x06,0x96],[0xe2,0x93,0xd4,0x36,0x0b,0x98],
	[0xe4,0x96,0xcf,0x2b,0x1c,0x8a],[0xe6,0x95,0xc6,0x20,0x11,0x84],
	[0xe8,0x9c,0xf9,0x11,0x32,0xae],[0xea,0x9f,0xf0,0x1a,0x3f,0xa0],
	[0xec,0x9a,0xeb,0x07,0x28,0xb2],[0xee,0x99,0xe2,0x0c,0x25,0xbc],
	[0xf0,0x88,0x95,0x65,0x6e,0xe6],[0xf2,0x8b,0x9c,0x6e,0x63,0xe8],
	[0xf4,0x8e,0x87,0x73,0x74,0xfa],[0xf6,0x8d,0x8e,0x78,0x79,0xf4],
	[0xf8,0x84,0xb1,0x49,0x5a,0xde],[0xfa,0x87,0xb8,0x42,0x57,0xd0],
	[0xfc,0x82,0xa3,0x5f,0x40,0xc2],[0xfe,0x81,0xaa,0x54,0x4d,0xcc],
	[0x1b,0x9b,0xec,0xf7,0xda,0x41],[0x19,0x98,0xe5,0xfc,0xd7,0x4f],
	[0x1f,0x9d,0xfe,0xe1,0xc0,0x5d],[0x1d,0x9e,0xf7,0xea,0xcd,0x53],
	[0x13,0x97,0xc8,0xdb,0xee,0x79],[0x11,0x94,0xc1,0xd0,0xe3,0x77],
	[0x17,0x91,0xda,0xcd,0xf4,0x65],[0x15,0x92,0xd3,0xc6,0xf9,0x6b],
	[0x0b,0x83,0xa4,0xaf,0xb2,0x31],[0x09,0x80,0xad,0xa4,0xbf,0x3f],
	[0x0f,0x85,0xb6,0xb9,0xa8,0x2d],[0x0d,0x86,0xbf,0xb2,0xa5,0x23],
	[0x03,0x8f,0x80,0x83,0x86,0x09],[0x01,0x8c,0x89,0x88,0x8b,0x07],
	[0x07,0x89,0x92,0x95,0x9c,0x15],[0x05,0x8a,0x9b,0x9e,0x91,0x1b],
	[0x3b,0xab,0x7c,0x47,0x0a,0xa1],[0x39,0xa8,0x75,0x4c,0x07,0xaf],
	[0x3f,0xad,0x6e,0x51,0x10,0xbd],[0x3d,0xae,0x67,0x5a,0x1d,0xb3],
	[0x33,0xa7,0x58,0x6b,0x3e,0x99],[0x31,0xa4,0x51,0x60,0x33,0x97],
	[0x37,0xa1,0x4a,0x7d,0x24,0x85],[0x35,0xa2,0x43,0x76,0x29,0x8b],
	[0x2b,0xb3,0x34,0x1f,0x62,0xd1],[0x29,0xb0,0x3d,0x14,0x6f,0xdf],
	[0x2f,0xb5,0x26,0x09,0x78,0xcd],[0x2d,0xb6,0x2f,0x02,0x75,0xc3],
	[0x23,0xbf,0x10,0x33,0x56,0xe9],[0x21,0xbc,0x19,0x38,0x5b,0xe7],
	[0x27,0xb9,0x02,0x25,0x4c,0xf5],[0x25,0xba,0x0b,0x2e,0x41,0xfb],
	[0x5b,0xfb,0xd7,0x8c,0x61,0x9a],[0x59,0xf8,0xde,0x87,0x6c,0x94],
	[0x5f,0xfd,0xc5,0x9a,0x7b,0x86],[0x5d,0xfe,0xcc,0x91,0x76,0x88],
	[0x53,0xf7,0xf3,0xa0,0x55,0xa2],[0x51,0xf4,0xfa,0xab,0x58,0xac],
	[0x57,0xf1,0xe1,0xb6,0x4f,0xbe],[0x55,0xf2,0xe8,0xbd,0x42,0xb0],
	[0x4b,0xe3,0x9f,0xd4,0x09,0xea],[0x49,0xe0,0x96,0xdf,0x04,0xe4],
	[0x4f,0xe5,0x8d,0xc2,0x13,0xf6],[0x4d,0xe6,0x84,0xc9,0x1e,0xf8],
	[0x43,0xef,0xbb,0xf8,0x3d,0xd2],[0x41,0xec,0xb2,0xf3,0x30,0xdc],
	[0x47,0xe9,0xa9,0xee,0x27,0xce],[0x45,0xea,0xa0,0xe5,0x2a,0xc0],
	[0x7b,0xcb,0x47,0x3c,0xb1,0x7a],[0x79,0xc8,0x4e,0x37,0xbc,0x74],
	[0x7f,0xcd,0x55,0x2a,0xab,0x66],[0x7d,0xce,0x5c,0x21,0xa6,0x68],
	[0x73,0xc7,0x63,0x10,0x85,0x42],[0x71,0xc4,0x6a,0x1b,0x88,0x4c],
	[0x77,0xc1,0x71,0x06,0x9f,0x5e],[0x75,0xc2,0x78,0x0d,0x92,0x50],
	[0x6b,0xd3,0x0f,0x64,0xd9,0x0a],[0x69,0xd0,0x06,0x6f,0xd4,0x04],
	[0x6f,0xd5,0x1d,0x72,0xc3,0x16],[0x6d,0xd6,0x14,0x79,0xce,0x18],
	[0x63,0xdf,0x2b,0x48,0xed,0x32],[0x61,0xdc,0x22,0x43,0xe0,0x3c],
	[0x67,0xd9,0x39,0x5e,0xf7,0x2e],[0x65,0xda,0x30,0x55,0xfa,0x20],
	[0x9b,0x5b,0x9a,0x01,0xb7,0xec],[0x99,0x58,0x93,0x0a,0xba,0xe2],
	[0x9f,0x5d,0x88,0x17,0xad,0xf0],[0x9d,0x5e,0x81,0x1c,0xa0,0xfe],
	[0x93,0x57,0xbe,0x2d,0x83,0xd4],[0x91,0x54,0xb7,0x26,0x8e,0xda],
	[0x97,0x51,0xac,0x3b,0x99,0xc8],[0x95,0x52,0xa5,0x30,0x94,0xc6],
	[0x8b,0x43,0xd2,0x59,0xdf,0x9c],[0x89,0x40,0xdb,0x52,0xd2,0x92],
	[0x8f,0x45,0xc0,0x4f,0xc5,0x80],[0x8d,0x46,0xc9,0x44,0xc8,0x8e],
	[0x83,0x4f,0xf6,0x75,0xeb,0xa4],[0x81,0x4c,0xff,0x7e,0xe6,0xaa],
	[0x87,0x49,0xe4,0x63,0xf1,0xb8],[0x85,0x4a,0xed,0x68,0xfc,0xb6],
	[0xbb,0x6b,0x0a,0xb1,0x67,0x0c],[0xb9,0x68,0x03,0xba,0x6a,0x02],
	[0xbf,0x6d,0x18,0xa7,0x7d,0x10],[0xbd,0x6e,0x11,0xac,0x70,0x1e],
	[0xb3,0x67,0x2e,0x9d,0x53,0x34],[0xb1,0x64,0x27,0x96,0x5e,0x3a],
	[0xb7,0x61,0x3c,0x8b,0x49,0x28],[0xb5,0x62,0x35,0x80,0x44,0x26],
	[0xab,0x73,0x42,0xe9,0x0f,0x7c],[0xa9,0x70,0x4b,0xe2,0x02,0x72],
	[0xaf,0x75,0x50,0xff,0x15,0x60],[0xad,0x76,0x59,0xf4,0x18,0x6e],
	[0xa3,0x7f,0x66,0xc5,0x3b,0x44],[0xa1,0x7c,0x6f,0xce,0x36,0x4a],
	[0xa7,0x79,0x74,0xd3,0x21,0x58],[0xa5,0x7a,0x7d,0xd8,0x2c,0x56],
	[0xdb,0x3b,0xa1,0x7a,0x0c,0x37],[0xd9,0x38,0xa8,0x71,0x01,0x39],
	[0xdf,0x3d,0xb3,0x6c,0x16,0x2b],[0xdd,0x3e,0xba,0x67,0x1b,0x25],
	[0xd3,0x37,0x85,0x56,0x38,0x0f],[0xd1,0x34,0x8c,0x5d,0x35,0x01],
	[0xd7,0x31,0x97,0x40,0x22,0x13],[0xd5,0x32,0x9e,0x4b,0x2f,0x1d],
	[0xcb,0x23,0xe9,0x22,0x64,0x47],[0xc9,0x20,0xe0,0x29,0x69,0x49],
	[0xcf,0x25,0xfb,0x34,0x7e,0x5b],[0xcd,0x26,0xf2,0x3f,0x73,0x55],
	[0xc3,0x2f,0xcd,0x0e,0x50,0x7f],[0xc1,0x2c,0xc4,0x05,0x5d,0x71],
	[0xc7,0x29,0xdf,0x18,0x4a,0x63],[0xc5,0x2a,0xd6,0x13,0x47,0x6d],
	[0xfb,0x0b,0x31,0xca,0xdc,0xd7],[0xf9,0x08,0x38,0xc1,0xd1,0xd9],
	[0xff,0x0d,0x23,0xdc,0xc6,0xcb],[0xfd,0x0e,0x2a,0xd7,0xcb,0xc5],
	[0xf3,0x07,0x15,0xe6,0xe8,0xef],[0xf1,0x04,0x1c,0xed,0xe5,0xe1],
	[0xf7,0x01,0x07,0xf0,0xf2,0xf3],[0xf5,0x02,0x0e,0xfb,0xff,0xfd],
	[0xeb,0x13,0x79,0x92,0xb4,0xa7],[0xe9,0x10,0x70,0x99,0xb9,0xa9],
	[0xef,0x15,0x6b,0x84,0xae,0xbb],[0xed,0x16,0x62,0x8f,0xa3,0xb5],
	[0xe3,0x1f,0x5d,0xbe,0x80,0x9f],[0xe1,0x1c,0x54,0xb5,0x8d,0x91],
	[0xe7,0x19,0x4f,0xa8,0x9a,0x83],[0xe5,0x1a,0x46,0xa3,0x97,0x8d]
];

    pub fn xor_buf_safe(in_buf: &[u8], out: &mut [u8], len: usize) {
        let mut idx: usize = ((0) as usize);
        idx = ((0) as usize);
        while (idx < len) {
            out[idx] ^= in_buf[idx];
            idx = (idx).wrapping_add(1);
        }
    }

    pub fn aes_encrypt_cbc_safe(in_buf: &[u8], in_len: usize, out: &mut [u8], key: &[u32], keysize: i32, iv: &[u8]) -> i32 {
        let mut buf_in: [u8; 16] = [0; 16];
        let mut buf_out: [u8; 16] = [0; 16];
        let mut iv_buf: [u8; 16] = [0; 16];
        let mut blocks: i32 = 0;
        let mut idx: i32 = 0;
        if ((in_len % ((16) as usize)) != ((0) as usize)) {
            return (0);
        }
        blocks = (((in_len / ((16) as usize))) as i32);
        iv_buf[..((16) as usize)].copy_from_slice(&iv[..((16) as usize)]);
        idx = 0;
        while (idx < blocks) {
            buf_in[..((16) as usize)].copy_from_slice(&in_buf[((idx * 16)) as usize..][..((16) as usize)]);
            xor_buf_safe(&iv_buf, &mut buf_in, ((16) as usize));
            aes_encrypt_safe(&buf_in, &mut buf_out, key, keysize);
            out[((idx * 16)) as usize..][..((16) as usize)].copy_from_slice(&buf_out[..((16) as usize)]);
            iv_buf[..((16) as usize)].copy_from_slice(&buf_out[..((16) as usize)]);
            idx += 1;
        }
        return (1);
    }

    pub fn aes_encrypt_cbc_mac_safe(in_buf: &[u8], in_len: usize, out: &mut [u8], key: &[u32], keysize: i32, iv: &[u8]) -> i32 {
        let mut buf_in: [u8; 16] = [0; 16];
        let mut buf_out: [u8; 16] = [0; 16];
        let mut iv_buf: [u8; 16] = [0; 16];
        let mut blocks: i32 = 0;
        let mut idx: i32 = 0;
        if ((in_len % ((16) as usize)) != ((0) as usize)) {
            return (0);
        }
        blocks = (((in_len / ((16) as usize))) as i32);
        iv_buf[..((16) as usize)].copy_from_slice(&iv[..((16) as usize)]);
        idx = 0;
        while (idx < blocks) {
            buf_in[..((16) as usize)].copy_from_slice(&in_buf[((idx * 16)) as usize..][..((16) as usize)]);
            xor_buf_safe(&iv_buf, &mut buf_in, ((16) as usize));
            aes_encrypt_safe(&buf_in, &mut buf_out, key, keysize);
            iv_buf[..((16) as usize)].copy_from_slice(&buf_out[..((16) as usize)]);
            idx += 1;
        }
        out[..((16) as usize)].copy_from_slice(&buf_out[..((16) as usize)]);
        return (1);
    }

    pub fn aes_decrypt_cbc_safe(in_buf: &[u8], in_len: usize, out: &mut [u8], key: &[u32], keysize: i32, iv: &[u8]) -> i32 {
        let mut buf_in: [u8; 16] = [0; 16];
        let mut buf_out: [u8; 16] = [0; 16];
        let mut iv_buf: [u8; 16] = [0; 16];
        let mut blocks: i32 = 0;
        let mut idx: i32 = 0;
        if ((in_len % ((16) as usize)) != ((0) as usize)) {
            return (0);
        }
        blocks = (((in_len / ((16) as usize))) as i32);
        iv_buf[..((16) as usize)].copy_from_slice(&iv[..((16) as usize)]);
        idx = 0;
        while (idx < blocks) {
            buf_in[..((16) as usize)].copy_from_slice(&in_buf[((idx * 16)) as usize..][..((16) as usize)]);
            aes_decrypt_safe(&buf_in, &mut buf_out, key, keysize);
            xor_buf_safe(&iv_buf, &mut buf_out, ((16) as usize));
            out[((idx * 16)) as usize..][..((16) as usize)].copy_from_slice(&buf_out[..((16) as usize)]);
            iv_buf[..((16) as usize)].copy_from_slice(&buf_in[..((16) as usize)]);
            idx += 1;
        }
        return (1);
    }

    pub fn increment_iv_safe(iv: &mut [u8], counter_size: i32) {
        let mut idx: i32 = 0;
        idx = (16 - 1);
        while (idx >= (16 - counter_size)) {
            iv[(idx) as usize] = (iv[(idx) as usize]).wrapping_add(1);
            if ((((iv[(idx) as usize]) as i32) != 0) || (idx == (16 - counter_size))) {
                break;
            }
            idx -= 1;
        }
    }

    pub fn aes_encrypt_ctr_safe(in_buf: &[u8], in_len: usize, out: &mut [u8], key: &[u32], keysize: i32, iv: &[u8]) {
        let mut idx: usize = ((0) as usize);
        let mut last_block_length: usize = 0;
        let mut iv_buf: [u8; 16] = [0; 16];
        let mut out_buf: [u8; 16] = [0; 16];
        if true {
            out[..((in_len) as usize)].copy_from_slice(&in_buf[..((in_len) as usize)]);
        }
        iv_buf[..((16) as usize)].copy_from_slice(&iv[..((16) as usize)]);
        last_block_length = (in_len).wrapping_sub(((16) as usize));
        if (in_len > ((16) as usize)) {
            idx = ((0) as usize);
            while (idx < last_block_length) {
                aes_encrypt_safe(&iv_buf, &mut out_buf, key, keysize);
                xor_buf_safe(&out_buf, &mut out[(idx) as usize..], ((16) as usize));
                increment_iv_safe(&mut iv_buf, 16);
                idx = (idx).wrapping_add(((16) as usize));
            }
        }
        aes_encrypt_safe(&iv_buf, &mut out_buf, key, keysize);
        xor_buf_safe(&out_buf, &mut out[(idx) as usize..], (in_len).wrapping_sub(idx));
    }

    pub fn aes_decrypt_ctr_safe(in_buf: &[u8], in_len: usize, out: &mut [u8], key: &[u32], keysize: i32, iv: &[u8]) {
        aes_encrypt_ctr_safe(in_buf, in_len, out, key, keysize, iv);
    }

    pub fn aes_encrypt_ccm_safe(payload: &[u8], payload_len: u32, assoc: &[u8], assoc_len: u16, nonce: &[u8], nonce_len: u16, out: &mut [u8], out_len: &mut u32, mut mac_len: u32, key_str: &[u8], keysize: i32) -> i32 {
        let mut temp_iv: [u8; 16] = [0; 16];
        let mut counter: [u8; 16] = [0; 16];
        let mut mac: [u8; 16] = [0; 16];
        let mut buf: [u8; 4096] = [0; 4096];
        let mut __c_pos_buf: usize = 0;
        let mut end_of_buf: i32 = 0;
        let mut payload_len_store_size: i32 = 0;
        let mut key: [u32; 60] = [0; 60];
        if (((((((mac_len != ((4) as u32)) && (mac_len != ((6) as u32))) && (mac_len != ((8) as u32))) && (mac_len != ((10) as u32))) && (mac_len != ((12) as u32))) && (mac_len != ((14) as u32))) && (mac_len != ((16) as u32))) {
            return (0);
        }
        if ((((nonce_len) as i32) < 7) || (((nonce_len) as i32) > 13)) {
            return (0);
        }
        if (((assoc_len) as i32) > 32768) {
            return (0);
        }
        if false {
            return (0);
        }
        aes_key_setup_safe(key_str, &mut key, keysize);
        payload_len_store_size = ((16 - 1) - ((nonce_len) as i32));
        ccm_prepare_first_format_blk_safe(&mut buf, ((assoc_len) as i32), ((payload_len) as i32), payload_len_store_size, ((mac_len) as i32), nonce, ((nonce_len) as i32));
        end_of_buf = 16;
        ccm_format_assoc_data_safe(&mut buf, &mut end_of_buf, assoc, ((assoc_len) as i32));
        ccm_format_payload_data_safe(&mut buf, &mut end_of_buf, payload, ((payload_len) as i32));
        ccm_prepare_first_ctr_blk_safe(&mut counter, nonce, ((nonce_len) as i32), payload_len_store_size);
        temp_iv[..((16) as usize)].fill(Default::default());
        aes_encrypt_cbc_mac_safe(&buf, ((end_of_buf) as usize), &mut mac, &key, keysize, &temp_iv);
        out[..((payload_len) as usize)].copy_from_slice(&payload[..((payload_len) as usize)]);
        out[(payload_len) as usize..][..((mac_len) as usize)].copy_from_slice(&mac[..((mac_len) as usize)]);
        temp_iv[..((16) as usize)].copy_from_slice(&counter[..((16) as usize)]);
        increment_iv_safe(&mut temp_iv, ((((((16 - 1)) as u32)).wrapping_sub(mac_len)) as i32));
        aes_encrypt_ctr_safe(&({ let __src = &(out); let mut __buf = [0; 4096]; let __n = __src.len().min(4096); __buf[..__n].copy_from_slice(&__src[..__n]); __buf }), ((payload_len) as usize), out, &key, keysize, &temp_iv);
        aes_encrypt_ctr_safe(&({ let __src = &(out[(payload_len) as usize..]); let mut __buf = [0; 4096]; let __n = __src.len().min(4096); __buf[..__n].copy_from_slice(&__src[..__n]); __buf }), ((mac_len) as usize), &mut out[(payload_len) as usize..], &key, keysize, &counter);
        *out_len = (payload_len).wrapping_add(mac_len);
        return (1);
    }

    pub fn aes_decrypt_ccm_safe(ciphertext: &[u8], mut ciphertext_len: u32, assoc: &[u8], assoc_len: u16, nonce: &[u8], nonce_len: u16, plaintext: &mut [u8], plaintext_len: &mut u32, mac_len: u32, mac_auth: &mut i32, key_str: &[u8], keysize: i32) -> i32 {
        let mut temp_iv: [u8; 16] = [0; 16];
        let mut counter: [u8; 16] = [0; 16];
        let mut mac: [u8; 16] = [0; 16];
        let mut mac_buf: [u8; 16] = [0; 16];
        let mut buf: [u8; 4096] = [0; 4096];
        let mut __c_pos_buf: usize = 0;
        let mut end_of_buf: i32 = 0;
        let mut plaintext_len_store_size: i32 = 0;
        let mut key: [u32; 60] = [0; 60];
        if (ciphertext_len <= mac_len) {
            return (0);
        }
        if false {
            return (0);
        }
        aes_key_setup_safe(key_str, &mut key, keysize);
        *plaintext_len = (ciphertext_len).wrapping_sub(mac_len);
        plaintext_len_store_size = ((16 - 1) - ((nonce_len) as i32));
        plaintext[..((*plaintext_len) as usize)].copy_from_slice(&ciphertext[..((*plaintext_len) as usize)]);
        mac[..((mac_len) as usize)].copy_from_slice(&ciphertext[(*plaintext_len) as usize..][..((mac_len) as usize)]);
        ccm_prepare_first_ctr_blk_safe(&mut counter, nonce, ((nonce_len) as i32), plaintext_len_store_size);
        temp_iv[..((16) as usize)].copy_from_slice(&counter[..((16) as usize)]);
        increment_iv_safe(&mut temp_iv, ((((((16 - 1)) as u32)).wrapping_sub(mac_len)) as i32));
        aes_decrypt_ctr_safe(&({ let __src = &(plaintext); let mut __buf = [0; 4096]; let __n = __src.len().min(4096); __buf[..__n].copy_from_slice(&__src[..__n]); __buf }), ((*plaintext_len) as usize), plaintext, &key, keysize, &temp_iv);
        if true {
            aes_decrypt_ctr_safe(&({ let __src = &(mac); let mut __buf = [0; 4096]; let __n = __src.len().min(4096); __buf[..__n].copy_from_slice(&__src[..__n]); __buf }), ((mac_len) as usize), &mut mac, &key, keysize, &counter);
            plaintext_len_store_size = ((16 - 1) - ((nonce_len) as i32));
            ccm_prepare_first_format_blk_safe(&mut buf, ((assoc_len) as i32), ((*plaintext_len) as i32), plaintext_len_store_size, ((mac_len) as i32), nonce, ((nonce_len) as i32));
            end_of_buf = 16;
            ccm_format_assoc_data_safe(&mut buf, &mut end_of_buf, assoc, ((assoc_len) as i32));
            ccm_format_payload_data_safe(&mut buf, &mut end_of_buf, &*plaintext, ((*plaintext_len) as i32));
            temp_iv[..((16) as usize)].fill(Default::default());
            aes_encrypt_cbc_mac_safe(&buf, ((end_of_buf) as usize), &mut mac_buf, &key, keysize, &temp_iv);
            if (((if mac[..((mac_len) as usize)] == mac_buf[..((mac_len) as usize)] { 0 } else { 1 })) == 0) {
                *mac_auth = 1;
            } else {
                *mac_auth = 0;
                plaintext[..((*plaintext_len) as usize)].fill(Default::default());
            }
        }
        return (1);
    }

    pub fn ccm_prepare_first_ctr_blk_safe(counter: &mut [u8], nonce: &[u8], nonce_len: i32, payload_len_store_size: i32) {
        counter[..((16) as usize)].fill(Default::default());
        counter[(0) as usize] = (((((payload_len_store_size - 1)) & 0x07)) as u8);
        counter[(1) as usize..][..((nonce_len) as usize)].copy_from_slice(&nonce[..((nonce_len) as usize)]);
    }

    pub fn ccm_prepare_first_format_blk_safe(buf: &mut [u8], assoc_len: i32, payload_len: i32, payload_len_store_size: i32, mac_len: i32, nonce: &[u8], nonce_len: i32) {
        buf[(0) as usize] = (((((((((((mac_len - 2)) / 2)) & 0x07)) << (3))) | ((((payload_len_store_size - 1)) & 0x07)))) as u8);
        if (assoc_len > 0) {
            buf[(0) as usize] = (buf[(0) as usize]).wrapping_add(((0x40) as u8));
        }
        buf[(1) as usize..][..((nonce_len) as usize)].copy_from_slice(&nonce[..((nonce_len) as usize)]);
        buf[((1 + nonce_len)) as usize..][..((((16 - 1) - nonce_len)) as usize)].fill(Default::default());
        buf[(15) as usize] = (((payload_len & 0x000000FF)) as u8);
        buf[(14) as usize] = (((((payload_len >> (8))) & 0x000000FF)) as u8);
    }

    pub fn ccm_format_assoc_data_safe(mut buf: &mut [u8], end_of_buf: &mut i32, assoc: &[u8], assoc_len: i32) {
        let mut pad: i32 = 0;
        buf[((*end_of_buf + 1)) as usize] = (((assoc_len & 0x00FF)) as u8);
        buf[(*end_of_buf) as usize] = (((((assoc_len >> (8))) & 0x00FF)) as u8);
        *end_of_buf += 2;
        buf[(*end_of_buf) as usize..][..((assoc_len) as usize)].copy_from_slice(&assoc[..((assoc_len) as usize)]);
        *end_of_buf += assoc_len;
        pad = (16 - ((*end_of_buf % 16)));
        if (pad == 16) {
            pad = 0;
        }
        buf[(*end_of_buf) as usize..][..((pad) as usize)].fill(Default::default());
        *end_of_buf += pad;
    }

    pub fn ccm_format_payload_data_safe(mut buf: &mut [u8], end_of_buf: &mut i32, payload: &[u8], payload_len: i32) {
        let mut pad: i32 = 0;
        buf[(*end_of_buf) as usize..][..((payload_len) as usize)].copy_from_slice(&payload[..((payload_len) as usize)]);
        *end_of_buf += payload_len;
        pad = (*end_of_buf % 16);
        if (pad != 0) {
            pad = (16 - pad);
        }
        buf[(*end_of_buf) as usize..][..((pad) as usize)].fill(Default::default());
        *end_of_buf += pad;
    }

    pub fn SubWord_safe(word: u32) -> u32 {
        let mut result: u32 = ((0) as u32);
        result = ((((aes_sbox[(((((word) as u32).wrapping_shr((4) as u32)) & ((0x0000000F) as u32))) as usize][((word & ((0x0000000F) as u32))) as usize]) as i32)) as u32);
        result = (result).wrapping_add((((((((aes_sbox[(((((word) as u32).wrapping_shr((12) as u32)) & ((0x0000000F) as u32))) as usize][(((((word) as u32).wrapping_shr((8) as u32)) & ((0x0000000F) as u32))) as usize])) as u32))) as u32).wrapping_shl((8) as u32)));
        result = (result).wrapping_add((((((((aes_sbox[(((((word) as u32).wrapping_shr((20) as u32)) & ((0x0000000F) as u32))) as usize][(((((word) as u32).wrapping_shr((16) as u32)) & ((0x0000000F) as u32))) as usize])) as u32))) as u32).wrapping_shl((16) as u32)));
        result = (result).wrapping_add((((((((aes_sbox[(((((word) as u32).wrapping_shr((28) as u32)) & ((0x0000000F) as u32))) as usize][(((((word) as u32).wrapping_shr((24) as u32)) & ((0x0000000F) as u32))) as usize])) as u32))) as u32).wrapping_shl((24) as u32)));
        return (result);
    }

    pub fn aes_key_setup_safe(key: &[u8], w: &mut [u32], keysize: i32) {
        let mut Nb: i32 = 4;
        let mut Nr: i32 = 0;
        let mut Nk: i32 = 0;
        let mut idx: i32 = 0;
        let mut temp: u32 = 0;
        let mut Rcon: [u32; 15] = [((0x01000000) as u32), ((0x02000000) as u32), ((0x04000000) as u32), ((0x08000000) as u32), ((0x10000000) as u32), ((0x20000000) as u32), ((0x40000000) as u32), 0x80000000u32, ((0x1b000000) as u32), ((0x36000000) as u32), ((0x6c000000) as u32), 0xd8000000u32, 0xab000000u32, ((0x4d000000) as u32), 0x9a000000u32];
        loop {
            match (keysize) {
                128 => {
                    Nr = 10;
                    Nk = 4;
                }
                192 => {
                    Nr = 12;
                    Nk = 6;
                }
                256 => {
                    Nr = 14;
                    Nk = 8;
                }
                _ => {
                    return;
                }
            }
            break;
        }
        idx = 0;
        while (idx < Nk) {
            w[(idx) as usize] = ((((((((((key[((4 * idx)) as usize])) as u32))) as u32).wrapping_shl((24) as u32)) | ((((((key[(((4 * idx) + 1)) as usize])) as u32)) as u32).wrapping_shl((16) as u32))) | (((((((key[(((4 * idx) + 2)) as usize])) as u32))) as u32).wrapping_shl((8) as u32))) | (((key[(((4 * idx) + 3)) as usize])) as u32));
            idx += 1;
        }
        idx = Nk;
        while (idx < (Nb * ((Nr + 1)))) {
            temp = w[((idx - 1)) as usize];
            if (((idx % Nk)) == 0) {
                temp = (SubWord_safe(((((((temp)) as u32).wrapping_shl((8) as u32)) | ((((temp)) as u32).wrapping_shr((24) as u32))))) ^ Rcon[((((idx - 1)) / Nk)) as usize]);
            } else if ((Nk > 6) && (((idx % Nk)) == 4)) {
                temp = SubWord_safe(temp);
            }
            w[(idx) as usize] = (w[((idx - Nk)) as usize] ^ temp);
            idx += 1;
        }
    }

    pub fn AddRoundKey_safe(state: &mut [[u8; 4]], w: &[u32]) {
        let mut subkey: [u8; 4] = [0; 4];
        subkey[(0) as usize] = ((((w[(0) as usize]) as u32).wrapping_shr((24) as u32)) as u8);
        subkey[(1) as usize] = ((((w[(0) as usize]) as u32).wrapping_shr((16) as u32)) as u8);
        subkey[(2) as usize] = ((((w[(0) as usize]) as u32).wrapping_shr((8) as u32)) as u8);
        subkey[(3) as usize] = ((w[(0) as usize]) as u8);
        state[(0) as usize][(0) as usize] ^= subkey[(0) as usize];
        state[(1) as usize][(0) as usize] ^= subkey[(1) as usize];
        state[(2) as usize][(0) as usize] ^= subkey[(2) as usize];
        state[(3) as usize][(0) as usize] ^= subkey[(3) as usize];
        subkey[(0) as usize] = ((((w[(1) as usize]) as u32).wrapping_shr((24) as u32)) as u8);
        subkey[(1) as usize] = ((((w[(1) as usize]) as u32).wrapping_shr((16) as u32)) as u8);
        subkey[(2) as usize] = ((((w[(1) as usize]) as u32).wrapping_shr((8) as u32)) as u8);
        subkey[(3) as usize] = ((w[(1) as usize]) as u8);
        state[(0) as usize][(1) as usize] ^= subkey[(0) as usize];
        state[(1) as usize][(1) as usize] ^= subkey[(1) as usize];
        state[(2) as usize][(1) as usize] ^= subkey[(2) as usize];
        state[(3) as usize][(1) as usize] ^= subkey[(3) as usize];
        subkey[(0) as usize] = ((((w[(2) as usize]) as u32).wrapping_shr((24) as u32)) as u8);
        subkey[(1) as usize] = ((((w[(2) as usize]) as u32).wrapping_shr((16) as u32)) as u8);
        subkey[(2) as usize] = ((((w[(2) as usize]) as u32).wrapping_shr((8) as u32)) as u8);
        subkey[(3) as usize] = ((w[(2) as usize]) as u8);
        state[(0) as usize][(2) as usize] ^= subkey[(0) as usize];
        state[(1) as usize][(2) as usize] ^= subkey[(1) as usize];
        state[(2) as usize][(2) as usize] ^= subkey[(2) as usize];
        state[(3) as usize][(2) as usize] ^= subkey[(3) as usize];
        subkey[(0) as usize] = ((((w[(3) as usize]) as u32).wrapping_shr((24) as u32)) as u8);
        subkey[(1) as usize] = ((((w[(3) as usize]) as u32).wrapping_shr((16) as u32)) as u8);
        subkey[(2) as usize] = ((((w[(3) as usize]) as u32).wrapping_shr((8) as u32)) as u8);
        subkey[(3) as usize] = ((w[(3) as usize]) as u8);
        state[(0) as usize][(3) as usize] ^= subkey[(0) as usize];
        state[(1) as usize][(3) as usize] ^= subkey[(1) as usize];
        state[(2) as usize][(3) as usize] ^= subkey[(2) as usize];
        state[(3) as usize][(3) as usize] ^= subkey[(3) as usize];
    }

    pub fn SubBytes_safe(state: &mut [[u8; 4]]) {
        state[(0) as usize][(0) as usize] = aes_sbox[(((((state[(0) as usize][(0) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(0) as usize][(0) as usize]) as i32) & 0x0F)) as usize];
        state[(0) as usize][(1) as usize] = aes_sbox[(((((state[(0) as usize][(1) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(0) as usize][(1) as usize]) as i32) & 0x0F)) as usize];
        state[(0) as usize][(2) as usize] = aes_sbox[(((((state[(0) as usize][(2) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(0) as usize][(2) as usize]) as i32) & 0x0F)) as usize];
        state[(0) as usize][(3) as usize] = aes_sbox[(((((state[(0) as usize][(3) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(0) as usize][(3) as usize]) as i32) & 0x0F)) as usize];
        state[(1) as usize][(0) as usize] = aes_sbox[(((((state[(1) as usize][(0) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(1) as usize][(0) as usize]) as i32) & 0x0F)) as usize];
        state[(1) as usize][(1) as usize] = aes_sbox[(((((state[(1) as usize][(1) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(1) as usize][(1) as usize]) as i32) & 0x0F)) as usize];
        state[(1) as usize][(2) as usize] = aes_sbox[(((((state[(1) as usize][(2) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(1) as usize][(2) as usize]) as i32) & 0x0F)) as usize];
        state[(1) as usize][(3) as usize] = aes_sbox[(((((state[(1) as usize][(3) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(1) as usize][(3) as usize]) as i32) & 0x0F)) as usize];
        state[(2) as usize][(0) as usize] = aes_sbox[(((((state[(2) as usize][(0) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(2) as usize][(0) as usize]) as i32) & 0x0F)) as usize];
        state[(2) as usize][(1) as usize] = aes_sbox[(((((state[(2) as usize][(1) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(2) as usize][(1) as usize]) as i32) & 0x0F)) as usize];
        state[(2) as usize][(2) as usize] = aes_sbox[(((((state[(2) as usize][(2) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(2) as usize][(2) as usize]) as i32) & 0x0F)) as usize];
        state[(2) as usize][(3) as usize] = aes_sbox[(((((state[(2) as usize][(3) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(2) as usize][(3) as usize]) as i32) & 0x0F)) as usize];
        state[(3) as usize][(0) as usize] = aes_sbox[(((((state[(3) as usize][(0) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(3) as usize][(0) as usize]) as i32) & 0x0F)) as usize];
        state[(3) as usize][(1) as usize] = aes_sbox[(((((state[(3) as usize][(1) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(3) as usize][(1) as usize]) as i32) & 0x0F)) as usize];
        state[(3) as usize][(2) as usize] = aes_sbox[(((((state[(3) as usize][(2) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(3) as usize][(2) as usize]) as i32) & 0x0F)) as usize];
        state[(3) as usize][(3) as usize] = aes_sbox[(((((state[(3) as usize][(3) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(3) as usize][(3) as usize]) as i32) & 0x0F)) as usize];
    }

    pub fn InvSubBytes_safe(state: &mut [[u8; 4]]) {
        state[(0) as usize][(0) as usize] = aes_invsbox[(((((state[(0) as usize][(0) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(0) as usize][(0) as usize]) as i32) & 0x0F)) as usize];
        state[(0) as usize][(1) as usize] = aes_invsbox[(((((state[(0) as usize][(1) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(0) as usize][(1) as usize]) as i32) & 0x0F)) as usize];
        state[(0) as usize][(2) as usize] = aes_invsbox[(((((state[(0) as usize][(2) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(0) as usize][(2) as usize]) as i32) & 0x0F)) as usize];
        state[(0) as usize][(3) as usize] = aes_invsbox[(((((state[(0) as usize][(3) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(0) as usize][(3) as usize]) as i32) & 0x0F)) as usize];
        state[(1) as usize][(0) as usize] = aes_invsbox[(((((state[(1) as usize][(0) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(1) as usize][(0) as usize]) as i32) & 0x0F)) as usize];
        state[(1) as usize][(1) as usize] = aes_invsbox[(((((state[(1) as usize][(1) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(1) as usize][(1) as usize]) as i32) & 0x0F)) as usize];
        state[(1) as usize][(2) as usize] = aes_invsbox[(((((state[(1) as usize][(2) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(1) as usize][(2) as usize]) as i32) & 0x0F)) as usize];
        state[(1) as usize][(3) as usize] = aes_invsbox[(((((state[(1) as usize][(3) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(1) as usize][(3) as usize]) as i32) & 0x0F)) as usize];
        state[(2) as usize][(0) as usize] = aes_invsbox[(((((state[(2) as usize][(0) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(2) as usize][(0) as usize]) as i32) & 0x0F)) as usize];
        state[(2) as usize][(1) as usize] = aes_invsbox[(((((state[(2) as usize][(1) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(2) as usize][(1) as usize]) as i32) & 0x0F)) as usize];
        state[(2) as usize][(2) as usize] = aes_invsbox[(((((state[(2) as usize][(2) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(2) as usize][(2) as usize]) as i32) & 0x0F)) as usize];
        state[(2) as usize][(3) as usize] = aes_invsbox[(((((state[(2) as usize][(3) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(2) as usize][(3) as usize]) as i32) & 0x0F)) as usize];
        state[(3) as usize][(0) as usize] = aes_invsbox[(((((state[(3) as usize][(0) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(3) as usize][(0) as usize]) as i32) & 0x0F)) as usize];
        state[(3) as usize][(1) as usize] = aes_invsbox[(((((state[(3) as usize][(1) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(3) as usize][(1) as usize]) as i32) & 0x0F)) as usize];
        state[(3) as usize][(2) as usize] = aes_invsbox[(((((state[(3) as usize][(2) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(3) as usize][(2) as usize]) as i32) & 0x0F)) as usize];
        state[(3) as usize][(3) as usize] = aes_invsbox[(((((state[(3) as usize][(3) as usize]) as u32)) as u32).wrapping_shr((4) as u32)) as usize][((((state[(3) as usize][(3) as usize]) as i32) & 0x0F)) as usize];
    }

    pub fn ShiftRows_safe(state: &mut [[u8; 4]]) {
        let mut t: i32 = 0;
        t = ((state[(1) as usize][(0) as usize]) as i32);
        state[(1) as usize][(0) as usize] = state[(1) as usize][(1) as usize];
        state[(1) as usize][(1) as usize] = state[(1) as usize][(2) as usize];
        state[(1) as usize][(2) as usize] = state[(1) as usize][(3) as usize];
        state[(1) as usize][(3) as usize] = ((t) as u8);
        t = ((state[(2) as usize][(0) as usize]) as i32);
        state[(2) as usize][(0) as usize] = state[(2) as usize][(2) as usize];
        state[(2) as usize][(2) as usize] = ((t) as u8);
        t = ((state[(2) as usize][(1) as usize]) as i32);
        state[(2) as usize][(1) as usize] = state[(2) as usize][(3) as usize];
        state[(2) as usize][(3) as usize] = ((t) as u8);
        t = ((state[(3) as usize][(0) as usize]) as i32);
        state[(3) as usize][(0) as usize] = state[(3) as usize][(3) as usize];
        state[(3) as usize][(3) as usize] = state[(3) as usize][(2) as usize];
        state[(3) as usize][(2) as usize] = state[(3) as usize][(1) as usize];
        state[(3) as usize][(1) as usize] = ((t) as u8);
    }

    pub fn InvShiftRows_safe(state: &mut [[u8; 4]]) {
        let mut t: i32 = 0;
        t = ((state[(1) as usize][(3) as usize]) as i32);
        state[(1) as usize][(3) as usize] = state[(1) as usize][(2) as usize];
        state[(1) as usize][(2) as usize] = state[(1) as usize][(1) as usize];
        state[(1) as usize][(1) as usize] = state[(1) as usize][(0) as usize];
        state[(1) as usize][(0) as usize] = ((t) as u8);
        t = ((state[(2) as usize][(3) as usize]) as i32);
        state[(2) as usize][(3) as usize] = state[(2) as usize][(1) as usize];
        state[(2) as usize][(1) as usize] = ((t) as u8);
        t = ((state[(2) as usize][(2) as usize]) as i32);
        state[(2) as usize][(2) as usize] = state[(2) as usize][(0) as usize];
        state[(2) as usize][(0) as usize] = ((t) as u8);
        t = ((state[(3) as usize][(3) as usize]) as i32);
        state[(3) as usize][(3) as usize] = state[(3) as usize][(0) as usize];
        state[(3) as usize][(0) as usize] = state[(3) as usize][(1) as usize];
        state[(3) as usize][(1) as usize] = state[(3) as usize][(2) as usize];
        state[(3) as usize][(2) as usize] = ((t) as u8);
    }

    pub fn MixColumns_safe(state: &mut [[u8; 4]]) {
        let mut col: [u8; 4] = [0; 4];
        col[(0) as usize] = state[(0) as usize][(0) as usize];
        col[(1) as usize] = state[(1) as usize][(0) as usize];
        col[(2) as usize] = state[(2) as usize][(0) as usize];
        col[(3) as usize] = state[(3) as usize][(0) as usize];
        state[(0) as usize][(0) as usize] = gf_mul[(col[(0) as usize]) as usize][(0) as usize];
        state[(0) as usize][(0) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(1) as usize];
        state[(0) as usize][(0) as usize] ^= col[(2) as usize];
        state[(0) as usize][(0) as usize] ^= col[(3) as usize];
        state[(1) as usize][(0) as usize] = col[(0) as usize];
        state[(1) as usize][(0) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(0) as usize];
        state[(1) as usize][(0) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(1) as usize];
        state[(1) as usize][(0) as usize] ^= col[(3) as usize];
        state[(2) as usize][(0) as usize] = col[(0) as usize];
        state[(2) as usize][(0) as usize] ^= col[(1) as usize];
        state[(2) as usize][(0) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(0) as usize];
        state[(2) as usize][(0) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(1) as usize];
        state[(3) as usize][(0) as usize] = gf_mul[(col[(0) as usize]) as usize][(1) as usize];
        state[(3) as usize][(0) as usize] ^= col[(1) as usize];
        state[(3) as usize][(0) as usize] ^= col[(2) as usize];
        state[(3) as usize][(0) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(0) as usize];
        col[(0) as usize] = state[(0) as usize][(1) as usize];
        col[(1) as usize] = state[(1) as usize][(1) as usize];
        col[(2) as usize] = state[(2) as usize][(1) as usize];
        col[(3) as usize] = state[(3) as usize][(1) as usize];
        state[(0) as usize][(1) as usize] = gf_mul[(col[(0) as usize]) as usize][(0) as usize];
        state[(0) as usize][(1) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(1) as usize];
        state[(0) as usize][(1) as usize] ^= col[(2) as usize];
        state[(0) as usize][(1) as usize] ^= col[(3) as usize];
        state[(1) as usize][(1) as usize] = col[(0) as usize];
        state[(1) as usize][(1) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(0) as usize];
        state[(1) as usize][(1) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(1) as usize];
        state[(1) as usize][(1) as usize] ^= col[(3) as usize];
        state[(2) as usize][(1) as usize] = col[(0) as usize];
        state[(2) as usize][(1) as usize] ^= col[(1) as usize];
        state[(2) as usize][(1) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(0) as usize];
        state[(2) as usize][(1) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(1) as usize];
        state[(3) as usize][(1) as usize] = gf_mul[(col[(0) as usize]) as usize][(1) as usize];
        state[(3) as usize][(1) as usize] ^= col[(1) as usize];
        state[(3) as usize][(1) as usize] ^= col[(2) as usize];
        state[(3) as usize][(1) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(0) as usize];
        col[(0) as usize] = state[(0) as usize][(2) as usize];
        col[(1) as usize] = state[(1) as usize][(2) as usize];
        col[(2) as usize] = state[(2) as usize][(2) as usize];
        col[(3) as usize] = state[(3) as usize][(2) as usize];
        state[(0) as usize][(2) as usize] = gf_mul[(col[(0) as usize]) as usize][(0) as usize];
        state[(0) as usize][(2) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(1) as usize];
        state[(0) as usize][(2) as usize] ^= col[(2) as usize];
        state[(0) as usize][(2) as usize] ^= col[(3) as usize];
        state[(1) as usize][(2) as usize] = col[(0) as usize];
        state[(1) as usize][(2) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(0) as usize];
        state[(1) as usize][(2) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(1) as usize];
        state[(1) as usize][(2) as usize] ^= col[(3) as usize];
        state[(2) as usize][(2) as usize] = col[(0) as usize];
        state[(2) as usize][(2) as usize] ^= col[(1) as usize];
        state[(2) as usize][(2) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(0) as usize];
        state[(2) as usize][(2) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(1) as usize];
        state[(3) as usize][(2) as usize] = gf_mul[(col[(0) as usize]) as usize][(1) as usize];
        state[(3) as usize][(2) as usize] ^= col[(1) as usize];
        state[(3) as usize][(2) as usize] ^= col[(2) as usize];
        state[(3) as usize][(2) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(0) as usize];
        col[(0) as usize] = state[(0) as usize][(3) as usize];
        col[(1) as usize] = state[(1) as usize][(3) as usize];
        col[(2) as usize] = state[(2) as usize][(3) as usize];
        col[(3) as usize] = state[(3) as usize][(3) as usize];
        state[(0) as usize][(3) as usize] = gf_mul[(col[(0) as usize]) as usize][(0) as usize];
        state[(0) as usize][(3) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(1) as usize];
        state[(0) as usize][(3) as usize] ^= col[(2) as usize];
        state[(0) as usize][(3) as usize] ^= col[(3) as usize];
        state[(1) as usize][(3) as usize] = col[(0) as usize];
        state[(1) as usize][(3) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(0) as usize];
        state[(1) as usize][(3) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(1) as usize];
        state[(1) as usize][(3) as usize] ^= col[(3) as usize];
        state[(2) as usize][(3) as usize] = col[(0) as usize];
        state[(2) as usize][(3) as usize] ^= col[(1) as usize];
        state[(2) as usize][(3) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(0) as usize];
        state[(2) as usize][(3) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(1) as usize];
        state[(3) as usize][(3) as usize] = gf_mul[(col[(0) as usize]) as usize][(1) as usize];
        state[(3) as usize][(3) as usize] ^= col[(1) as usize];
        state[(3) as usize][(3) as usize] ^= col[(2) as usize];
        state[(3) as usize][(3) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(0) as usize];
    }

    pub fn InvMixColumns_safe(state: &mut [[u8; 4]]) {
        let mut col: [u8; 4] = [0; 4];
        col[(0) as usize] = state[(0) as usize][(0) as usize];
        col[(1) as usize] = state[(1) as usize][(0) as usize];
        col[(2) as usize] = state[(2) as usize][(0) as usize];
        col[(3) as usize] = state[(3) as usize][(0) as usize];
        state[(0) as usize][(0) as usize] = gf_mul[(col[(0) as usize]) as usize][(5) as usize];
        state[(0) as usize][(0) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(3) as usize];
        state[(0) as usize][(0) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(4) as usize];
        state[(0) as usize][(0) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(2) as usize];
        state[(1) as usize][(0) as usize] = gf_mul[(col[(0) as usize]) as usize][(2) as usize];
        state[(1) as usize][(0) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(5) as usize];
        state[(1) as usize][(0) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(3) as usize];
        state[(1) as usize][(0) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(4) as usize];
        state[(2) as usize][(0) as usize] = gf_mul[(col[(0) as usize]) as usize][(4) as usize];
        state[(2) as usize][(0) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(2) as usize];
        state[(2) as usize][(0) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(5) as usize];
        state[(2) as usize][(0) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(3) as usize];
        state[(3) as usize][(0) as usize] = gf_mul[(col[(0) as usize]) as usize][(3) as usize];
        state[(3) as usize][(0) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(4) as usize];
        state[(3) as usize][(0) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(2) as usize];
        state[(3) as usize][(0) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(5) as usize];
        col[(0) as usize] = state[(0) as usize][(1) as usize];
        col[(1) as usize] = state[(1) as usize][(1) as usize];
        col[(2) as usize] = state[(2) as usize][(1) as usize];
        col[(3) as usize] = state[(3) as usize][(1) as usize];
        state[(0) as usize][(1) as usize] = gf_mul[(col[(0) as usize]) as usize][(5) as usize];
        state[(0) as usize][(1) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(3) as usize];
        state[(0) as usize][(1) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(4) as usize];
        state[(0) as usize][(1) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(2) as usize];
        state[(1) as usize][(1) as usize] = gf_mul[(col[(0) as usize]) as usize][(2) as usize];
        state[(1) as usize][(1) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(5) as usize];
        state[(1) as usize][(1) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(3) as usize];
        state[(1) as usize][(1) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(4) as usize];
        state[(2) as usize][(1) as usize] = gf_mul[(col[(0) as usize]) as usize][(4) as usize];
        state[(2) as usize][(1) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(2) as usize];
        state[(2) as usize][(1) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(5) as usize];
        state[(2) as usize][(1) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(3) as usize];
        state[(3) as usize][(1) as usize] = gf_mul[(col[(0) as usize]) as usize][(3) as usize];
        state[(3) as usize][(1) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(4) as usize];
        state[(3) as usize][(1) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(2) as usize];
        state[(3) as usize][(1) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(5) as usize];
        col[(0) as usize] = state[(0) as usize][(2) as usize];
        col[(1) as usize] = state[(1) as usize][(2) as usize];
        col[(2) as usize] = state[(2) as usize][(2) as usize];
        col[(3) as usize] = state[(3) as usize][(2) as usize];
        state[(0) as usize][(2) as usize] = gf_mul[(col[(0) as usize]) as usize][(5) as usize];
        state[(0) as usize][(2) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(3) as usize];
        state[(0) as usize][(2) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(4) as usize];
        state[(0) as usize][(2) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(2) as usize];
        state[(1) as usize][(2) as usize] = gf_mul[(col[(0) as usize]) as usize][(2) as usize];
        state[(1) as usize][(2) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(5) as usize];
        state[(1) as usize][(2) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(3) as usize];
        state[(1) as usize][(2) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(4) as usize];
        state[(2) as usize][(2) as usize] = gf_mul[(col[(0) as usize]) as usize][(4) as usize];
        state[(2) as usize][(2) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(2) as usize];
        state[(2) as usize][(2) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(5) as usize];
        state[(2) as usize][(2) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(3) as usize];
        state[(3) as usize][(2) as usize] = gf_mul[(col[(0) as usize]) as usize][(3) as usize];
        state[(3) as usize][(2) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(4) as usize];
        state[(3) as usize][(2) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(2) as usize];
        state[(3) as usize][(2) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(5) as usize];
        col[(0) as usize] = state[(0) as usize][(3) as usize];
        col[(1) as usize] = state[(1) as usize][(3) as usize];
        col[(2) as usize] = state[(2) as usize][(3) as usize];
        col[(3) as usize] = state[(3) as usize][(3) as usize];
        state[(0) as usize][(3) as usize] = gf_mul[(col[(0) as usize]) as usize][(5) as usize];
        state[(0) as usize][(3) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(3) as usize];
        state[(0) as usize][(3) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(4) as usize];
        state[(0) as usize][(3) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(2) as usize];
        state[(1) as usize][(3) as usize] = gf_mul[(col[(0) as usize]) as usize][(2) as usize];
        state[(1) as usize][(3) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(5) as usize];
        state[(1) as usize][(3) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(3) as usize];
        state[(1) as usize][(3) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(4) as usize];
        state[(2) as usize][(3) as usize] = gf_mul[(col[(0) as usize]) as usize][(4) as usize];
        state[(2) as usize][(3) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(2) as usize];
        state[(2) as usize][(3) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(5) as usize];
        state[(2) as usize][(3) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(3) as usize];
        state[(3) as usize][(3) as usize] = gf_mul[(col[(0) as usize]) as usize][(3) as usize];
        state[(3) as usize][(3) as usize] ^= gf_mul[(col[(1) as usize]) as usize][(4) as usize];
        state[(3) as usize][(3) as usize] ^= gf_mul[(col[(2) as usize]) as usize][(2) as usize];
        state[(3) as usize][(3) as usize] ^= gf_mul[(col[(3) as usize]) as usize][(5) as usize];
    }

    pub fn aes_encrypt_safe(in_buf: &[u8], out: &mut [u8], key: &[u32], keysize: i32) {
        let mut state: [[u8; 4]; 4] = [[0; 4]; 4];
        state[(0) as usize][(0) as usize] = in_buf[(0) as usize];
        state[(1) as usize][(0) as usize] = in_buf[(1) as usize];
        state[(2) as usize][(0) as usize] = in_buf[(2) as usize];
        state[(3) as usize][(0) as usize] = in_buf[(3) as usize];
        state[(0) as usize][(1) as usize] = in_buf[(4) as usize];
        state[(1) as usize][(1) as usize] = in_buf[(5) as usize];
        state[(2) as usize][(1) as usize] = in_buf[(6) as usize];
        state[(3) as usize][(1) as usize] = in_buf[(7) as usize];
        state[(0) as usize][(2) as usize] = in_buf[(8) as usize];
        state[(1) as usize][(2) as usize] = in_buf[(9) as usize];
        state[(2) as usize][(2) as usize] = in_buf[(10) as usize];
        state[(3) as usize][(2) as usize] = in_buf[(11) as usize];
        state[(0) as usize][(3) as usize] = in_buf[(12) as usize];
        state[(1) as usize][(3) as usize] = in_buf[(13) as usize];
        state[(2) as usize][(3) as usize] = in_buf[(14) as usize];
        state[(3) as usize][(3) as usize] = in_buf[(15) as usize];
        AddRoundKey_safe(&mut state, &key[(0) as usize..]);
        SubBytes_safe(&mut state);
        ShiftRows_safe(&mut state);
        MixColumns_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(4) as usize..]);
        SubBytes_safe(&mut state);
        ShiftRows_safe(&mut state);
        MixColumns_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(8) as usize..]);
        SubBytes_safe(&mut state);
        ShiftRows_safe(&mut state);
        MixColumns_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(12) as usize..]);
        SubBytes_safe(&mut state);
        ShiftRows_safe(&mut state);
        MixColumns_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(16) as usize..]);
        SubBytes_safe(&mut state);
        ShiftRows_safe(&mut state);
        MixColumns_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(20) as usize..]);
        SubBytes_safe(&mut state);
        ShiftRows_safe(&mut state);
        MixColumns_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(24) as usize..]);
        SubBytes_safe(&mut state);
        ShiftRows_safe(&mut state);
        MixColumns_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(28) as usize..]);
        SubBytes_safe(&mut state);
        ShiftRows_safe(&mut state);
        MixColumns_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(32) as usize..]);
        SubBytes_safe(&mut state);
        ShiftRows_safe(&mut state);
        MixColumns_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(36) as usize..]);
        if (keysize != 128) {
            SubBytes_safe(&mut state);
            ShiftRows_safe(&mut state);
            MixColumns_safe(&mut state);
            AddRoundKey_safe(&mut state, &key[(40) as usize..]);
            SubBytes_safe(&mut state);
            ShiftRows_safe(&mut state);
            MixColumns_safe(&mut state);
            AddRoundKey_safe(&mut state, &key[(44) as usize..]);
            if (keysize != 192) {
                SubBytes_safe(&mut state);
                ShiftRows_safe(&mut state);
                MixColumns_safe(&mut state);
                AddRoundKey_safe(&mut state, &key[(48) as usize..]);
                SubBytes_safe(&mut state);
                ShiftRows_safe(&mut state);
                MixColumns_safe(&mut state);
                AddRoundKey_safe(&mut state, &key[(52) as usize..]);
                SubBytes_safe(&mut state);
                ShiftRows_safe(&mut state);
                AddRoundKey_safe(&mut state, &key[(56) as usize..]);
            } else {
                SubBytes_safe(&mut state);
                ShiftRows_safe(&mut state);
                AddRoundKey_safe(&mut state, &key[(48) as usize..]);
            }
        } else {
            SubBytes_safe(&mut state);
            ShiftRows_safe(&mut state);
            AddRoundKey_safe(&mut state, &key[(40) as usize..]);
        }
        out[(0) as usize] = state[(0) as usize][(0) as usize];
        out[(1) as usize] = state[(1) as usize][(0) as usize];
        out[(2) as usize] = state[(2) as usize][(0) as usize];
        out[(3) as usize] = state[(3) as usize][(0) as usize];
        out[(4) as usize] = state[(0) as usize][(1) as usize];
        out[(5) as usize] = state[(1) as usize][(1) as usize];
        out[(6) as usize] = state[(2) as usize][(1) as usize];
        out[(7) as usize] = state[(3) as usize][(1) as usize];
        out[(8) as usize] = state[(0) as usize][(2) as usize];
        out[(9) as usize] = state[(1) as usize][(2) as usize];
        out[(10) as usize] = state[(2) as usize][(2) as usize];
        out[(11) as usize] = state[(3) as usize][(2) as usize];
        out[(12) as usize] = state[(0) as usize][(3) as usize];
        out[(13) as usize] = state[(1) as usize][(3) as usize];
        out[(14) as usize] = state[(2) as usize][(3) as usize];
        out[(15) as usize] = state[(3) as usize][(3) as usize];
    }

    pub fn aes_decrypt_safe(in_buf: &[u8], out: &mut [u8], key: &[u32], keysize: i32) {
        let mut state: [[u8; 4]; 4] = [[0; 4]; 4];
        state[(0) as usize][(0) as usize] = in_buf[(0) as usize];
        state[(1) as usize][(0) as usize] = in_buf[(1) as usize];
        state[(2) as usize][(0) as usize] = in_buf[(2) as usize];
        state[(3) as usize][(0) as usize] = in_buf[(3) as usize];
        state[(0) as usize][(1) as usize] = in_buf[(4) as usize];
        state[(1) as usize][(1) as usize] = in_buf[(5) as usize];
        state[(2) as usize][(1) as usize] = in_buf[(6) as usize];
        state[(3) as usize][(1) as usize] = in_buf[(7) as usize];
        state[(0) as usize][(2) as usize] = in_buf[(8) as usize];
        state[(1) as usize][(2) as usize] = in_buf[(9) as usize];
        state[(2) as usize][(2) as usize] = in_buf[(10) as usize];
        state[(3) as usize][(2) as usize] = in_buf[(11) as usize];
        state[(0) as usize][(3) as usize] = in_buf[(12) as usize];
        state[(1) as usize][(3) as usize] = in_buf[(13) as usize];
        state[(2) as usize][(3) as usize] = in_buf[(14) as usize];
        state[(3) as usize][(3) as usize] = in_buf[(15) as usize];
        if (keysize > 128) {
            if (keysize > 192) {
                AddRoundKey_safe(&mut state, &key[(56) as usize..]);
                InvShiftRows_safe(&mut state);
                InvSubBytes_safe(&mut state);
                AddRoundKey_safe(&mut state, &key[(52) as usize..]);
                InvMixColumns_safe(&mut state);
                InvShiftRows_safe(&mut state);
                InvSubBytes_safe(&mut state);
                AddRoundKey_safe(&mut state, &key[(48) as usize..]);
                InvMixColumns_safe(&mut state);
            } else {
                AddRoundKey_safe(&mut state, &key[(48) as usize..]);
            }
            InvShiftRows_safe(&mut state);
            InvSubBytes_safe(&mut state);
            AddRoundKey_safe(&mut state, &key[(44) as usize..]);
            InvMixColumns_safe(&mut state);
            InvShiftRows_safe(&mut state);
            InvSubBytes_safe(&mut state);
            AddRoundKey_safe(&mut state, &key[(40) as usize..]);
            InvMixColumns_safe(&mut state);
        } else {
            AddRoundKey_safe(&mut state, &key[(40) as usize..]);
        }
        InvShiftRows_safe(&mut state);
        InvSubBytes_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(36) as usize..]);
        InvMixColumns_safe(&mut state);
        InvShiftRows_safe(&mut state);
        InvSubBytes_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(32) as usize..]);
        InvMixColumns_safe(&mut state);
        InvShiftRows_safe(&mut state);
        InvSubBytes_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(28) as usize..]);
        InvMixColumns_safe(&mut state);
        InvShiftRows_safe(&mut state);
        InvSubBytes_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(24) as usize..]);
        InvMixColumns_safe(&mut state);
        InvShiftRows_safe(&mut state);
        InvSubBytes_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(20) as usize..]);
        InvMixColumns_safe(&mut state);
        InvShiftRows_safe(&mut state);
        InvSubBytes_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(16) as usize..]);
        InvMixColumns_safe(&mut state);
        InvShiftRows_safe(&mut state);
        InvSubBytes_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(12) as usize..]);
        InvMixColumns_safe(&mut state);
        InvShiftRows_safe(&mut state);
        InvSubBytes_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(8) as usize..]);
        InvMixColumns_safe(&mut state);
        InvShiftRows_safe(&mut state);
        InvSubBytes_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(4) as usize..]);
        InvMixColumns_safe(&mut state);
        InvShiftRows_safe(&mut state);
        InvSubBytes_safe(&mut state);
        AddRoundKey_safe(&mut state, &key[(0) as usize..]);
        out[(0) as usize] = state[(0) as usize][(0) as usize];
        out[(1) as usize] = state[(1) as usize][(0) as usize];
        out[(2) as usize] = state[(2) as usize][(0) as usize];
        out[(3) as usize] = state[(3) as usize][(0) as usize];
        out[(4) as usize] = state[(0) as usize][(1) as usize];
        out[(5) as usize] = state[(1) as usize][(1) as usize];
        out[(6) as usize] = state[(2) as usize][(1) as usize];
        out[(7) as usize] = state[(3) as usize][(1) as usize];
        out[(8) as usize] = state[(0) as usize][(2) as usize];
        out[(9) as usize] = state[(1) as usize][(2) as usize];
        out[(10) as usize] = state[(2) as usize][(2) as usize];
        out[(11) as usize] = state[(3) as usize][(2) as usize];
        out[(12) as usize] = state[(0) as usize][(3) as usize];
        out[(13) as usize] = state[(1) as usize][(3) as usize];
        out[(14) as usize] = state[(2) as usize][(3) as usize];
        out[(15) as usize] = state[(3) as usize][(3) as usize];
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn xor_buf(in_buf: *const u8, out: *mut u8, len: usize) {
    let in_buf_slice = unsafe { core::slice::from_raw_parts(in_buf, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    safe_core::xor_buf_safe(in_buf_slice, out_slice, len)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn aes_encrypt_cbc(in_buf: *const u8, in_len: usize, out: *mut u8, key: *const u32, keysize: i32, iv: *const u8) -> i32 {
    let in_buf_slice = unsafe { core::slice::from_raw_parts(in_buf, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let iv_slice = unsafe { core::slice::from_raw_parts(iv, 3usize) };
    safe_core::aes_encrypt_cbc_safe(in_buf_slice, in_len, out_slice, key_slice, keysize, iv_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn aes_encrypt_cbc_mac(in_buf: *const u8, in_len: usize, out: *mut u8, key: *const u32, keysize: i32, iv: *const u8) -> i32 {
    let in_buf_slice = unsafe { core::slice::from_raw_parts(in_buf, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let iv_slice = unsafe { core::slice::from_raw_parts(iv, 3usize) };
    safe_core::aes_encrypt_cbc_mac_safe(in_buf_slice, in_len, out_slice, key_slice, keysize, iv_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn aes_decrypt_cbc(in_buf: *const u8, in_len: usize, out: *mut u8, key: *const u32, keysize: i32, iv: *const u8) -> i32 {
    let in_buf_slice = unsafe { core::slice::from_raw_parts(in_buf, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let iv_slice = unsafe { core::slice::from_raw_parts(iv, 3usize) };
    safe_core::aes_decrypt_cbc_safe(in_buf_slice, in_len, out_slice, key_slice, keysize, iv_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn increment_iv(iv: *mut u8, counter_size: i32) {
    let iv_slice = unsafe { core::slice::from_raw_parts_mut(iv, 3usize) };
    safe_core::increment_iv_safe(iv_slice, counter_size)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn aes_encrypt_ctr(in_buf: *const u8, in_len: usize, out: *mut u8, key: *const u32, keysize: i32, iv: *const u8) {
    let in_buf_slice = unsafe { core::slice::from_raw_parts(in_buf, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let iv_slice = unsafe { core::slice::from_raw_parts(iv, 3usize) };
    safe_core::aes_encrypt_ctr_safe(in_buf_slice, in_len, out_slice, key_slice, keysize, iv_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn aes_decrypt_ctr(in_buf: *const u8, in_len: usize, out: *mut u8, key: *const u32, keysize: i32, iv: *const u8) {
    let in_buf_slice = unsafe { core::slice::from_raw_parts(in_buf, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let iv_slice = unsafe { core::slice::from_raw_parts(iv, 3usize) };
    safe_core::aes_decrypt_ctr_safe(in_buf_slice, in_len, out_slice, key_slice, keysize, iv_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn aes_encrypt_ccm(payload: *const u8, payload_len: u32, assoc: *const u8, assoc_len: u16, nonce: *const u8, nonce_len: u16, out: *mut u8, out_len: *mut u32, mac_len: u32, key_str: *const u8, keysize: i32) -> i32 {
    let payload_slice = unsafe { core::slice::from_raw_parts(payload, 3usize) };
    let assoc_slice = unsafe { core::slice::from_raw_parts(assoc, 3usize) };
    let nonce_slice = unsafe { core::slice::from_raw_parts(nonce, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    let out_len_ref = unsafe { &mut *out_len };
    let key_str_slice = unsafe { core::slice::from_raw_parts(key_str, 3usize) };
    safe_core::aes_encrypt_ccm_safe(payload_slice, payload_len, assoc_slice, assoc_len, nonce_slice, nonce_len, out_slice, out_len_ref, mac_len, key_str_slice, keysize)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn aes_decrypt_ccm(ciphertext: *const u8, ciphertext_len: u32, assoc: *const u8, assoc_len: u16, nonce: *const u8, nonce_len: u16, plaintext: *mut u8, plaintext_len: *mut u32, mac_len: u32, mac_auth: *mut i32, key_str: *const u8, keysize: i32) -> i32 {
    let ciphertext_slice = unsafe { core::slice::from_raw_parts(ciphertext, 3usize) };
    let assoc_slice = unsafe { core::slice::from_raw_parts(assoc, 3usize) };
    let nonce_slice = unsafe { core::slice::from_raw_parts(nonce, 3usize) };
    let plaintext_slice = unsafe { core::slice::from_raw_parts_mut(plaintext, 3usize) };
    let plaintext_len_ref = unsafe { &mut *plaintext_len };
    let mac_auth_ref = unsafe { &mut *mac_auth };
    let key_str_slice = unsafe { core::slice::from_raw_parts(key_str, 3usize) };
    safe_core::aes_decrypt_ccm_safe(ciphertext_slice, ciphertext_len, assoc_slice, assoc_len, nonce_slice, nonce_len, plaintext_slice, plaintext_len_ref, mac_len, mac_auth_ref, key_str_slice, keysize)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ccm_prepare_first_ctr_blk(counter: *mut u8, nonce: *const u8, nonce_len: i32, payload_len_store_size: i32) {
    let counter_slice = unsafe { core::slice::from_raw_parts_mut(counter, 3usize) };
    let nonce_slice = unsafe { core::slice::from_raw_parts(nonce, 3usize) };
    safe_core::ccm_prepare_first_ctr_blk_safe(counter_slice, nonce_slice, nonce_len, payload_len_store_size)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ccm_prepare_first_format_blk(buf: *mut u8, assoc_len: i32, payload_len: i32, payload_len_store_size: i32, mac_len: i32, nonce: *const u8, nonce_len: i32) {
    let buf_slice = unsafe { core::slice::from_raw_parts_mut(buf, 3usize) };
    let nonce_slice = unsafe { core::slice::from_raw_parts(nonce, 3usize) };
    safe_core::ccm_prepare_first_format_blk_safe(buf_slice, assoc_len, payload_len, payload_len_store_size, mac_len, nonce_slice, nonce_len)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ccm_format_assoc_data(buf: *mut u8, end_of_buf: *mut i32, assoc: *const u8, assoc_len: i32) {
    let buf_slice = unsafe { core::slice::from_raw_parts_mut(buf, 3usize) };
    let end_of_buf_ref = unsafe { &mut *end_of_buf };
    let assoc_slice = unsafe { core::slice::from_raw_parts(assoc, 3usize) };
    safe_core::ccm_format_assoc_data_safe(buf_slice, end_of_buf_ref, assoc_slice, assoc_len)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ccm_format_payload_data(buf: *mut u8, end_of_buf: *mut i32, payload: *const u8, payload_len: i32) {
    let buf_slice = unsafe { core::slice::from_raw_parts_mut(buf, 3usize) };
    let end_of_buf_ref = unsafe { &mut *end_of_buf };
    let payload_slice = unsafe { core::slice::from_raw_parts(payload, 3usize) };
    safe_core::ccm_format_payload_data_safe(buf_slice, end_of_buf_ref, payload_slice, payload_len)
}

#[no_mangle]
pub extern "C" fn SubWord(word: u32) -> u32 {
    safe_core::SubWord_safe(word)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn aes_key_setup(key: *const u8, w: *mut u32, keysize: i32) {
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let w_slice = unsafe { core::slice::from_raw_parts_mut(w, 3usize) };
    safe_core::aes_key_setup_safe(key_slice, w_slice, keysize)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn AddRoundKey(state: *mut [u8; 4], w: *const u32) {
    let state_slice = unsafe { core::slice::from_raw_parts_mut(state, 3usize) };
    let w_slice = unsafe { core::slice::from_raw_parts(w, 3usize) };
    safe_core::AddRoundKey_safe(state_slice, w_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn SubBytes(state: *mut [u8; 4]) {
    let state_slice = unsafe { core::slice::from_raw_parts_mut(state, 3usize) };
    safe_core::SubBytes_safe(state_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn InvSubBytes(state: *mut [u8; 4]) {
    let state_slice = unsafe { core::slice::from_raw_parts_mut(state, 3usize) };
    safe_core::InvSubBytes_safe(state_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ShiftRows(state: *mut [u8; 4]) {
    let state_slice = unsafe { core::slice::from_raw_parts_mut(state, 3usize) };
    safe_core::ShiftRows_safe(state_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn InvShiftRows(state: *mut [u8; 4]) {
    let state_slice = unsafe { core::slice::from_raw_parts_mut(state, 3usize) };
    safe_core::InvShiftRows_safe(state_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn MixColumns(state: *mut [u8; 4]) {
    let state_slice = unsafe { core::slice::from_raw_parts_mut(state, 3usize) };
    safe_core::MixColumns_safe(state_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn InvMixColumns(state: *mut [u8; 4]) {
    let state_slice = unsafe { core::slice::from_raw_parts_mut(state, 3usize) };
    safe_core::InvMixColumns_safe(state_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn aes_encrypt(in_buf: *const u8, out: *mut u8, key: *const u32, keysize: i32) {
    let in_buf_slice = unsafe { core::slice::from_raw_parts(in_buf, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    safe_core::aes_encrypt_safe(in_buf_slice, out_slice, key_slice, keysize)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn aes_decrypt(in_buf: *const u8, out: *mut u8, key: *const u32, keysize: i32) {
    let in_buf_slice = unsafe { core::slice::from_raw_parts(in_buf, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    safe_core::aes_decrypt_safe(in_buf_slice, out_slice, key_slice, keysize)
}

