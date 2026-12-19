use std::sync::atomic::{AtomicU8, Ordering};

use crate::{
    dto::transposition_cache_entry::{TranspositionCacheEntry, TranspositionCacheEntryReadOnly},
    utils::consts::{TRANSPOSITION_CACHE_SIZE, TT_AGE_WEIGHT},
};

#[repr(align(64))]
#[derive(Default, Debug)]
pub struct Bucket {
    pub entries: [TranspositionCacheEntry; 4],
}

#[derive(Debug)]
pub struct TranspositionTable {
    pub table: Vec<Bucket>,
    pub age: AtomicU8,
}

impl Default for TranspositionTable {
    fn default() -> Self {
        Self {
            age: AtomicU8::new(0),
            table: (0..TRANSPOSITION_CACHE_SIZE)
                .map(|_| Bucket::default())
                .collect(),
        }
    }
}

impl TranspositionTable {
    pub fn with_size_mb(mb: usize) -> Self {
        let buckets = (mb * 1024 * 1024 / size_of::<Bucket>()).max(1);
        let buckets = 1 << buckets.ilog2();
        Self {
            age: AtomicU8::new(0),
            table: (0..buckets).map(|_| Bucket::default()).collect(),
        }
    }
    pub fn new_search(&self) {
        let age = self.age.load(Ordering::Relaxed);
        self.age.store(age.wrapping_add(1), Ordering::Relaxed);
    }

    pub fn clear(&self) {
        self.age.store(0, Ordering::Relaxed);
        for bucket in &self.table {
            for slot in &bucket.entries {
                slot.store(TranspositionCacheEntryReadOnly::default());
            }
        }
    }

    fn get_index(&self, hash: usize) -> usize {
        hash & (self.table.len() - 1)
    }

    pub fn tt_probe(&self, hash: u64) -> TranspositionCacheEntryReadOnly {
        let index = self.get_index(hash as usize);
        for slot in &self.table[index].entries {
            let e = TranspositionCacheEntryReadOnly::from(slot);
            if e.key() == hash {
                return e;
            }
        }
        TranspositionCacheEntryReadOnly::default()
    }

    #[cfg(test)]
    pub fn tt_write(&self, entry: TranspositionCacheEntryReadOnly) {
        let key = entry.key();
        let bucket = &self.table[self.get_index(key as usize)];
        let i = bucket
            .entries
            .iter()
            .position(|e| TranspositionCacheEntryReadOnly::from(e).key() == key)
            .unwrap_or(0);
        bucket.entries[i].store(entry);
    }

    pub fn tt_store(&self, entry: &mut TranspositionCacheEntryReadOnly) {
        let age = self.age.load(Ordering::Relaxed);
        entry.set_age(age);
        let key = entry.key();
        let bucket = &self.table[self.get_index(key as usize)];

        let snaps: [TranspositionCacheEntryReadOnly; 4] =
            std::array::from_fn(|i| TranspositionCacheEntryReadOnly::from(&bucket.entries[i]));

        // a) same position: replace it, unless a quiescence result would overwrite a deeper one
        if let Some(i) = snaps.iter().position(|s| s.key() == key) {
            if entry.depth() == 0 && snaps[i].depth() > 0 {
                return;
            }
            bucket.entries[i].store(*entry);
            return;
        }

        // b) otherwise replace the least valuable slot: shallow and old
        let value = |s: &TranspositionCacheEntryReadOnly| {
            if s.key() == 0 {
                return i32::MIN; // empty slot: always first
            }
            s.depth() as i32 - TT_AGE_WEIGHT * (age.wrapping_sub(s.age()) & 0b11_1111) as i32
        };
        let i = (0..4).min_by_key(|&i| value(&snaps[i])).unwrap();
        bucket.entries[i].store(*entry);
    }
}
