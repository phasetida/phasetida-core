//! This file is AI-Generated and stability is unverified

#![allow(clippy::tuple_array_conversions)]

const EMPTY: u32 = u32::MAX;

pub trait VertexKey: Copy {
    fn bit_eq(&self, other: &Self) -> bool;
    fn bit_hash(&self) -> u64;
}

#[inline]
const fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[inline]
fn canon_f32(v: f32) -> u32 {
    (if v == 0.0 { 0.0 } else { v }).to_bits()
}

#[inline]
fn canon_f64(v: f64) -> u64 {
    (if v == 0.0 { 0.0 } else { v }).to_bits()
}

impl VertexKey for [f32; 2] {
    #[inline]
    fn bit_eq(&self, other: &Self) -> bool {
        canon_f32(self[0]) == canon_f32(other[0]) && canon_f32(self[1]) == canon_f32(other[1])
    }

    #[inline]
    fn bit_hash(&self) -> u64 {
        mix64(u64::from(canon_f32(self[0])) | (u64::from(canon_f32(self[1])) << 32))
    }
}

impl VertexKey for [f64; 2] {
    #[inline]
    fn bit_eq(&self, other: &Self) -> bool {
        canon_f64(self[0]) == canon_f64(other[0]) && canon_f64(self[1]) == canon_f64(other[1])
    }

    #[inline]
    fn bit_hash(&self) -> u64 {
        mix64(canon_f64(self[0]) ^ mix64(canon_f64(self[1])))
    }
}

impl VertexKey for (f64, f64) {
    #[inline]
    fn bit_eq(&self, other: &Self) -> bool {
        [self.0, self.1].bit_eq(&[other.0, other.1])
    }

    #[inline]
    fn bit_hash(&self) -> u64 {
        [self.0, self.1].bit_hash()
    }
}

impl VertexKey for geo::Coord<f64> {
    #[inline]
    fn bit_eq(&self, other: &Self) -> bool {
        [self.x, self.y].bit_eq(&[other.x, other.y])
    }

    #[inline]
    fn bit_hash(&self) -> u64 {
        [self.x, self.y].bit_hash()
    }
}

pub fn dedup_indexed_with<V: VertexKey>(
    vertex_count: usize,
    get_vertex: impl Fn(usize) -> V,
    indices: &[usize],
) -> (Vec<V>, Vec<u32>) {
    if vertex_count == 0 || indices.is_empty() {
        return (Vec::new(), Vec::new());
    }
    assert!(
        vertex_count < EMPTY as usize,
        "vertex count must be < u32::MAX"
    );
    let max_unique = vertex_count.min(indices.len());
    let bucket_count = (max_unique + (max_unique >> 1) + 1)
        .next_power_of_two()
        .max(4);
    let mask = bucket_count - 1;
    let mut input_remap = vec![EMPTY; vertex_count];
    let mut buckets = vec![EMPTY; bucket_count];
    let mut out_vertices = Vec::with_capacity(max_unique);
    let mut out_indices = Vec::with_capacity(indices.len());
    for &orig_idx in indices {
        let cached = input_remap[orig_idx];
        if cached != EMPTY {
            out_indices.push(cached);
            continue;
        }
        let v = get_vertex(orig_idx);
        let mut slot = (v.bit_hash() as usize) & mask;
        let mut step = 0usize;
        let new_id = loop {
            let entry = buckets[slot];
            if entry == EMPTY {
                let id = out_vertices.len() as u32;
                out_vertices.push(v);
                buckets[slot] = id;
                break id;
            }
            if out_vertices[entry as usize].bit_eq(&v) {
                break entry;
            }
            step += 1;
            slot = (slot + step) & mask;
        };
        input_remap[orig_idx] = new_id;
        out_indices.push(new_id);
    }
    (out_vertices, out_indices)
}

pub fn dedup_earcut_f64(flat_xy: &[f64], indices: &[usize]) -> (Vec<[f64; 2]>, Vec<u32>) {
    assert!(
        flat_xy.len().is_multiple_of(2),
        "flat_xy length must be even"
    );
    dedup_indexed_with(
        flat_xy.len() / 2,
        |i| [flat_xy[i * 2], flat_xy[i * 2 + 1]],
        indices,
    )
}
