use crypto_algorithms::aes_test::safe_core::aes_test_safe;
use crypto_algorithms::arcfour_test::safe_core::rc4_test_safe;
use crypto_algorithms::base64_test::safe_core::base64_test_safe;
use crypto_algorithms::blowfish_test::safe_core::blowfish_test_safe;
use crypto_algorithms::des_test::safe_core::des_test_safe;
use crypto_algorithms::md2_test::safe_core::md2_test_safe;
use crypto_algorithms::md5::safe_core::{md5_final_safe, md5_init_safe, md5_update_safe};
use crypto_algorithms::md5::MD5_CTX;
use crypto_algorithms::md5_test::safe_core::md5_test_safe;
use crypto_algorithms::rot_13_test::safe_core::rot13_test_safe;
use crypto_algorithms::sha1_test::safe_core::sha1_test_safe;
use crypto_algorithms::sha256::safe_core::{
    sha256_final_safe, sha256_init_safe, sha256_update_safe,
};
use crypto_algorithms::sha256::SHA256_CTX;
use crypto_algorithms::sha256_test::safe_core::sha256_test_safe;

#[test]
fn upstream_aes_suite() {
    assert_ne!(aes_test_safe(), 0);
}

#[test]
fn upstream_arcfour_rc4_suite() {
    assert_ne!(rc4_test_safe(), 0);
}

#[test]
fn upstream_base64_suite() {
    assert_ne!(base64_test_safe(), 0);
}

#[test]
fn upstream_blowfish_suite() {
    assert_ne!(blowfish_test_safe(), 0);
}

#[test]
fn upstream_des_suite() {
    assert_ne!(des_test_safe(), 0);
}

#[test]
fn upstream_md2_suite() {
    assert_ne!(md2_test_safe(), 0);
}

#[test]
fn upstream_md5_suite() {
    assert_ne!(md5_test_safe(), 0);
}

#[test]
fn upstream_rot13_suite() {
    assert_ne!(rot13_test_safe(), 0);
}

#[test]
fn upstream_sha1_suite() {
    assert_ne!(sha1_test_safe(), 0);
}

#[test]
fn upstream_sha256_suite() {
    assert_ne!(sha256_test_safe(), 0);
}

#[test]
fn nist_sha256_abc_kat() {
    let mut ctx = SHA256_CTX::default();
    let mut digest = [0u8; 32];
    sha256_init_safe(&mut ctx);
    sha256_update_safe(&mut ctx, b"abc", 3);
    sha256_final_safe(&mut ctx, &mut digest);
    assert_eq!(
        digest,
        [
            0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
            0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
            0xf2, 0x00, 0x15, 0xad,
        ]
    );
}

#[test]
fn rfc1321_md5_abc_kat() {
    let mut ctx = MD5_CTX::default();
    let mut digest = [0u8; 16];
    md5_init_safe(&mut ctx);
    md5_update_safe(&mut ctx, b"abc", 3);
    md5_final_safe(&mut ctx, &mut digest);
    assert_eq!(
        digest,
        [
            0x90, 0x01, 0x50, 0x98, 0x3c, 0xd2, 0x4f, 0xb0, 0xd6, 0x96, 0x3f, 0x7d, 0x28, 0xe1,
            0x7f, 0x72,
        ]
    );
}
