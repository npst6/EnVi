// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Bộ nạp từ điển mở rộng rời (`envi.dict`, định dạng `ENVIDICT` v1) có kiểm tổng FNV-1a.
//!
//! Kiến trúc lõi nhẹ + từ điển rời:
//! - Khi chạy trần 1 tệp `EnVi.exe` (WinPE / USB): dùng bộ lõi tích hợp ~60 KiB, không đòi tệp kèm.
//! - Khi có tệp `envi.dict` bên cạnh ứng dụng hoặc thư mục cấu hình: tự động mở rộng kho từ Anh–Việt
//!   và cặp từ ghép tiếng Việt lên gấp 20× mà không làm phình kích thước nhị phân chính.

use std::sync::RwLock;

const MAGIC: &[u8; 8] = b"ENVIDICT";
const VERSION: u32 = 1;
const HEADER_LEN: usize = 40;
/// Trần cứng 8 MiB chống phình RAM khi nạp tệp ngoài.
const MAX_SIDECAR_BYTES: usize = 8 * 1024 * 1024;
const FNV_SEED_1: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_SEED_2: u64 = 0x8422_2325_cbf2_9ce4;

#[derive(Debug, Clone)]
pub struct SidecarDict {
    en_k: u64,
    en_bits: Vec<u8>,
    vn_pair_k: u64,
    vn_pair_bits: Vec<u8>,
}

static SIDECAR: RwLock<Option<SidecarDict>> = RwLock::new(None);

#[inline]
fn fnv1a_64_bytes(bytes: &[u8], seed: u64) -> u64 {
    let mut h = seed;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

#[inline]
fn fnv1a_64_ascii_lower(bytes: &[u8], seed: u64) -> u64 {
    let mut h = seed;
    for &b in bytes {
        h ^= u64::from(b.to_ascii_lowercase());
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn bloom_contains(bits: &[u8], k: u64, h1: u64, h2: u64) -> bool {
    if bits.is_empty() || k == 0 {
        return false;
    }
    let num_bits = (bits.len() as u64) * 8;
    let step = h2 | 1;
    let mut i = 0u64;
    while i < k {
        let bit = h1.wrapping_add(i.wrapping_mul(step)) % num_bits;
        let byte_idx = (bit >> 3) as usize;
        let mask = 1u8 << (bit & 7);
        if bits.get(byte_idx).copied().unwrap_or(0) & mask == 0 {
            return false;
        }
        i += 1;
    }
    true
}

impl SidecarDict {
    /// Đóng gói 2 bộ lọc thành tệp nhị phân `ENVIDICT` v1 kèm kiểm tổng FNV-1a.
    #[must_use]
    pub fn encode_bytes(en_k: u32, en_bits: &[u8], vn_pair_k: u32, vn_pair_bits: &[u8]) -> Vec<u8> {
        let mut payload = Vec::with_capacity(en_bits.len() + vn_pair_bits.len());
        payload.extend_from_slice(en_bits);
        payload.extend_from_slice(vn_pair_bits);
        let checksum = fnv1a_64_bytes(&payload, FNV_SEED_1);

        let mut out = Vec::with_capacity(HEADER_LEN + payload.len());
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&en_k.to_le_bytes());
        out.extend_from_slice(&(en_bits.len() as u32).to_le_bytes());
        out.extend_from_slice(&vn_pair_k.to_le_bytes());
        out.extend_from_slice(&(vn_pair_bits.len() as u32).to_le_bytes());
        out.extend_from_slice(&checksum.to_le_bytes());
        out.extend_from_slice(&payload);
        out
    }

    /// Giải mã và xác thực tệp `envi.dict` nhị phân (`ENVIDICT` v1 + FNV-1a).
    #[must_use]
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < HEADER_LEN || data.len() > MAX_SIDECAR_BYTES {
            return None;
        }
        if data.get(0..8)? != MAGIC {
            return None;
        }
        let ver = u32::from_le_bytes(data.get(8..12)?.try_into().ok()?);
        if ver != VERSION {
            return None;
        }
        let en_k = u32::from_le_bytes(data.get(16..20)?.try_into().ok()?);
        let en_len = u32::from_le_bytes(data.get(20..24)?.try_into().ok()?) as usize;
        let vn_pair_k = u32::from_le_bytes(data.get(24..28)?.try_into().ok()?);
        let vn_pair_len = u32::from_le_bytes(data.get(28..32)?.try_into().ok()?) as usize;
        let expected_sum = u64::from_le_bytes(data.get(32..40)?.try_into().ok()?);

        let payload_len = en_len.checked_add(vn_pair_len)?;
        let total = HEADER_LEN.checked_add(payload_len)?;
        if data.len() != total || en_k > 32 || vn_pair_k > 32 {
            return None;
        }
        let payload = data.get(HEADER_LEN..total)?;
        if fnv1a_64_bytes(payload, FNV_SEED_1) != expected_sum {
            return None;
        }
        let en_bits = payload.get(0..en_len)?.to_vec();
        let vn_pair_bits = payload.get(en_len..payload_len)?.to_vec();
        Some(Self {
            en_k: u64::from(en_k),
            en_bits,
            vn_pair_k: u64::from(vn_pair_k),
            vn_pair_bits,
        })
    }

    #[must_use]
    pub fn contains_en(&self, raw_ascii: &str) -> bool {
        if raw_ascii.len() < 2 || !raw_ascii.is_ascii() {
            return false;
        }
        let h1 = fnv1a_64_ascii_lower(raw_ascii.as_bytes(), FNV_SEED_1);
        let h2 = fnv1a_64_ascii_lower(raw_ascii.as_bytes(), FNV_SEED_2);
        bloom_contains(&self.en_bits, self.en_k, h1, h2)
    }

    #[must_use]
    pub fn contains_vn_pair(&self, key: &str) -> bool {
        if key.is_empty() {
            return false;
        }
        let h1 = fnv1a_64_bytes(key.as_bytes(), FNV_SEED_1);
        let h2 = fnv1a_64_bytes(key.as_bytes(), FNV_SEED_2);
        bloom_contains(&self.vn_pair_bits, self.vn_pair_k, h1, h2)
    }
}

/// Nạp hoặc nạp nóng đè từ điển rời `envi.dict` (trả `true` nếu hợp lệ và đã nạp).
pub fn load_sidecar_dict_bytes(data: &[u8]) -> bool {
    let Some(dict) = SidecarDict::from_bytes(data) else {
        return false;
    };
    let mut guard = match SIDECAR.write() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    *guard = Some(dict);
    true
}

#[inline]
pub(crate) fn sidecar_contains_en(raw_ascii: &str) -> bool {
    match SIDECAR.read() {
        Ok(guard) => guard.as_ref().is_some_and(|d| d.contains_en(raw_ascii)),
        Err(poisoned) => poisoned
            .into_inner()
            .as_ref()
            .is_some_and(|d| d.contains_en(raw_ascii)),
    }
}

#[inline]
pub(crate) fn sidecar_contains_vn_pair(key: &str) -> bool {
    match SIDECAR.read() {
        Ok(guard) => guard.as_ref().is_some_and(|d| d.contains_vn_pair(key)),
        Err(poisoned) => poisoned
            .into_inner()
            .as_ref()
            .is_some_and(|d| d.contains_vn_pair(key)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_tiny_bloom(words: &[&str], k: u64, bytes: usize, ascii_lower: bool) -> Vec<u8> {
        let mut buf = vec![0u8; bytes];
        let num_bits = (bytes as u64) * 8;
        for w in words {
            let (h1, h2) = if ascii_lower {
                (
                    fnv1a_64_ascii_lower(w.as_bytes(), FNV_SEED_1),
                    fnv1a_64_ascii_lower(w.as_bytes(), FNV_SEED_2) | 1,
                )
            } else {
                (
                    fnv1a_64_bytes(w.as_bytes(), FNV_SEED_1),
                    fnv1a_64_bytes(w.as_bytes(), FNV_SEED_2) | 1,
                )
            };
            for i in 0..k {
                let bit = h1.wrapping_add(i.wrapping_mul(h2)) % num_bits;
                if let Some(slot) = buf.get_mut((bit >> 3) as usize) {
                    *slot |= 1u8 << (bit & 7);
                }
            }
        }
        buf
    }

    #[test]
    fn sidecar_dict_roundtrips_and_rejects_corruption() {
        let en = build_tiny_bloom(&["kubernetes", "terraform"], 8, 64, true);
        let vp = build_tiny_bloom(&["công nghệ", "trí tuệ"], 8, 64, false);
        let raw = SidecarDict::encode_bytes(8, &en, 8, &vp);
        let parsed = SidecarDict::from_bytes(&raw);
        assert!(parsed.is_some());
        if let Some(dict) = parsed {
            assert!(dict.contains_en("Kubernetes"));
            assert!(dict.contains_en("terraform"));
            assert!(!dict.contains_en("khongco"));
            assert!(dict.contains_vn_pair("công nghệ"));
            assert!(dict.contains_vn_pair("trí tuệ"));
        }

        // Sửa 1 byte bất kỳ phải bị từ chối ngay bởi kiểm tổng FNV-1a.
        let mut tampered = raw;
        if let Some(last) = tampered.last_mut() {
            *last ^= 0xFF;
        }
        assert!(SidecarDict::from_bytes(&tampered).is_none());
        assert!(SidecarDict::from_bytes(b"SHORT").is_none());
    }

    #[test]
    fn sidecar_dict_allows_hot_reload_over_previous_dict() {
        let en_v1 = build_tiny_bloom(&["oldtoken"], 8, 64, true);
        let vp_v1 = build_tiny_bloom(&["cũ kỹ"], 8, 64, false);
        let raw_v1 = SidecarDict::encode_bytes(8, &en_v1, 8, &vp_v1);
        assert!(load_sidecar_dict_bytes(&raw_v1));
        assert!(sidecar_contains_en("oldtoken"));

        let en_v2 = build_tiny_bloom(&["newtoken"], 8, 64, true);
        let vp_v2 = build_tiny_bloom(&["mới tinh"], 8, 64, false);
        let raw_v2 = SidecarDict::encode_bytes(8, &en_v2, 8, &vp_v2);
        // Phải cho phép nạp nóng đè lên từ điển cũ khi tự đồng bộ bản envi.dict mới.
        assert!(load_sidecar_dict_bytes(&raw_v2));
        assert!(sidecar_contains_en("newtoken"));
        assert!(sidecar_contains_vn_pair("mới tinh"));
        assert!(!sidecar_contains_en("oldtoken"));
        if let Ok(mut guard) = SIDECAR.write() {
            *guard = None;
        }
    }
}
