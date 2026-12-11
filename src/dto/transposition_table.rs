use crate::{
    dto::transposition_cache_entry::TranspositionCacheEntry,
    utils::consts::{TRANSPOSITION_CACHE_SIZE, TT_AGE_WEIGHT},
};

#[derive(Debug)]
pub struct TranspositionTable {
    pub table: Box<[[TranspositionCacheEntry; 2]]>,
    pub age: u8,
}

impl Default for TranspositionTable {
    fn default() -> Self {
        Self {
            age: 0,
            table: vec![[TranspositionCacheEntry::default(); 2]; TRANSPOSITION_CACHE_SIZE]
                .into_boxed_slice(),
        }
    }
}

impl TranspositionTable {
    pub fn new_search(&mut self) {
        self.age = self.age.wrapping_add(1);
    }

    pub fn clear(&mut self) {
        self.age = 0;
        self.table.fill([TranspositionCacheEntry::default(); 2]);
    }

    fn get_index(hash: usize) -> usize {
        (hash & (TRANSPOSITION_CACHE_SIZE - 1)) as usize
    }
    pub fn tt_probe(&self, hash: u64) -> TranspositionCacheEntry {
        let index = Self::get_index(hash as usize);
        let entry = self.table[index];
        for i in entry {
            if i.key == hash {
                return i;
            }
        }

        TranspositionCacheEntry::default()
    }

    #[cfg(test)]
    pub fn slot_mut(&mut self, hash: u64) -> &mut TranspositionCacheEntry {
        let bucket = &mut self.table[Self::get_index(hash as usize)];
        let i = bucket.iter().position(|e| e.key == hash).unwrap_or(0);
        &mut bucket[i]
    }

    pub fn tt_store(&mut self, entry: &mut TranspositionCacheEntry) {
        entry.age = self.age;
        let age = self.age;
        let bucket = &mut self.table[Self::get_index(entry.key as usize)];

        // a) same position: replace it, unless a quiescence result would overwrite a deeper one
        if let Some(slot) = bucket.iter_mut().find(|e| e.key == entry.key) {
            if entry.depth == 0 && slot.depth > 0 {
                return;
            }
            *slot = *entry;
            return;
        }

        // b) otherwise replace the least valuable slot: shallow and old
        let value = |e: &TranspositionCacheEntry| {
            if e.key == 0 {
                return i32::MIN; // empty slot: always first
            }
            e.depth as i32 - TT_AGE_WEIGHT * age.wrapping_sub(e.age) as i32
        };
        let victim = bucket.iter_mut().min_by_key(|e| value(e)).unwrap();
        *victim = *entry;
    }

    pub fn len(&self) -> usize {
        self.table.len()
    }
}
