//! A cache with a memory budget: keep recently used resources (decoded textures, meshes,
//! baked lighting…) in RAM, and drop the least recently used ones when the budget is exceeded.
//!
//! Low-end PCs have little memory. A fixed budget, rather than a fixed entry count, keeps
//! the cache from crowding out the rest of the game. Entries can be pinned while the GPU
//! still uses them, so they are never evicted under its feet.
//!
//! Lookups and pin bookkeeping are O(1) on average. Insertion also walks LRU candidates
//! when eviction is needed. No dependencies, no `unsafe`.

#![forbid(unsafe_code)]

use std::borrow::Borrow;
use std::collections::HashMap;
use std::hash::Hash;

const NIL: usize = usize::MAX;

struct Node<K, V> {
    key: K,
    value: V,
    bytes: usize,
    pins: u32,
    prev: usize,
    next: usize,
}

/// Counters since creation or the last [`MemoryCache::reset_stats`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheStats {
    /// Lookups that found their entry.
    pub hits: u64,
    /// Lookups that did not.
    pub misses: u64,
    /// Entries dropped to respect the budget.
    pub evictions: u64,
}

/// Why an insertion was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertError {
    /// The value alone is larger than the whole budget.
    TooLarge,
    /// Pinned entries leave too little room; unpin some and retry.
    PinnedFull,
}

impl std::fmt::Display for InsertError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "value is larger than the cache budget",
            Self::PinnedFull => "not enough unpinned memory to make room",
        })
    }
}

impl std::error::Error for InsertError {}

/// Least-recently-used cache bounded by a byte budget.
pub struct MemoryCache<K, V> {
    budget: usize,
    used: usize,
    pinned_bytes: usize,
    map: HashMap<K, usize>,
    /// Slots; `None` once freed, reused through `free`.
    nodes: Vec<Option<Node<K, V>>>,
    free: Vec<usize>,
    /// Most recently used.
    head: usize,
    /// Least recently used.
    tail: usize,
    stats: CacheStats,
}

impl<K: Hash + Eq + Clone, V> MemoryCache<K, V> {
    /// Creates a cache that holds at most `budget_bytes` (as declared at insertion).
    pub fn new(budget_bytes: usize) -> Self {
        Self {
            budget: budget_bytes,
            used: 0,
            pinned_bytes: 0,
            map: HashMap::new(),
            nodes: Vec::new(),
            free: Vec::new(),
            head: NIL,
            tail: NIL,
            stats: CacheStats::default(),
        }
    }

    /// Budget given at creation, in bytes.
    pub fn budget(&self) -> usize {
        self.budget
    }

    /// Bytes currently held.
    pub fn used(&self) -> usize {
        self.used
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// True when the cache holds nothing.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Hit, miss and eviction counters.
    pub fn stats(&self) -> CacheStats {
        self.stats
    }

    /// Sets every counter back to zero.
    pub fn reset_stats(&mut self) {
        self.stats = CacheStats::default();
    }

    fn unlink(&mut self, i: usize) {
        let (p, n) = (self.node(i).prev, self.node(i).next);
        if p != NIL {
            self.node_mut(p).next = n;
        } else {
            self.head = n;
        }
        if n != NIL {
            self.node_mut(n).prev = p;
        } else {
            self.tail = p;
        }
    }

    fn push_front(&mut self, i: usize) {
        let head = self.head;
        let n = self.node_mut(i);
        n.prev = NIL;
        n.next = head;
        if head != NIL {
            self.node_mut(head).prev = i;
        }
        self.head = i;
        if self.tail == NIL {
            self.tail = i;
        }
    }

    /// Returns the value and marks it as recently used.
    pub fn get<Q>(&mut self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        match self.map.get(key).copied() {
            Some(i) => {
                self.stats.hits += 1;
                self.unlink(i);
                self.push_front(i);
                Some(&self.node(i).value)
            }
            None => {
                self.stats.misses += 1;
                None
            }
        }
    }

    /// True if present. Does not count as a use nor change statistics.
    pub fn contains<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.map.contains_key(key)
    }

    /// Inserts or replaces a value declared to occupy `bytes`, evicting least recently used
    /// unpinned entries as needed. Returns the evicted entries so the caller can release
    /// GPU or file resources they own.
    pub fn insert(&mut self, key: K, value: V, bytes: usize) -> Result<Vec<(K, V)>, InsertError> {
        if bytes > self.budget {
            return Err(InsertError::TooLarge);
        }
        let mut pins = 0;
        if let Some(i) = self.map.get(&key).copied() {
            pins = self.node(i).pins;
            self.remove_index(i);
        }
        if self.pinned_bytes + bytes > self.budget {
            return Err(InsertError::PinnedFull);
        }
        let mut evicted = Vec::new();
        let mut cursor = self.tail;
        while self.used + bytes > self.budget && cursor != NIL {
            let prev = self.node(cursor).prev;
            if self.node(cursor).pins == 0 {
                evicted.push(self.remove_index(cursor));
                self.stats.evictions += 1;
            }
            cursor = prev;
        }
        let node = Node { key: key.clone(), value, bytes, pins, prev: NIL, next: NIL };
        let i = match self.free.pop() {
            Some(i) => {
                self.nodes[i] = Some(node);
                i
            }
            None => {
                self.nodes.push(Some(node));
                self.nodes.len() - 1
            }
        };
        self.map.insert(key, i);
        self.used += bytes;
        if pins > 0 {
            self.pinned_bytes += bytes;
        }
        self.push_front(i);
        Ok(evicted)
    }

    fn node(&self, i: usize) -> &Node<K, V> {
        self.nodes[i].as_ref().expect("live node")
    }

    fn node_mut(&mut self, i: usize) -> &mut Node<K, V> {
        self.nodes[i].as_mut().expect("live node")
    }

    fn remove_index(&mut self, i: usize) -> (K, V) {
        self.unlink(i);
        let node = self.nodes[i].take().expect("live node");
        self.used -= node.bytes;
        if node.pins > 0 {
            self.pinned_bytes -= node.bytes;
        }
        self.map.remove(&node.key);
        self.free.push(i);
        (node.key, node.value)
    }

    /// Removes an entry, pinned or not, and returns its value.
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let i = self.map.get(key).copied()?;
        Some(self.remove_index(i).1)
    }

    /// Protects an entry from eviction until a matching [`MemoryCache::unpin`]. Pins nest.
    /// Returns false if the key is absent.
    pub fn pin<Q>(&mut self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        match self.map.get(key).copied() {
            Some(i) => {
                if self.node(i).pins == 0 {
                    self.pinned_bytes += self.node(i).bytes;
                }
                self.node_mut(i).pins += 1;
                true
            }
            None => false,
        }
    }

    /// Releases one pin. Returns false if the key is absent or was not pinned.
    pub fn unpin<Q>(&mut self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        match self.map.get(key).copied() {
            Some(i) if self.node(i).pins > 0 => {
                self.node_mut(i).pins -= 1;
                if self.node(i).pins == 0 {
                    self.pinned_bytes -= self.node(i).bytes;
                }
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_least_recently_used_first() {
        let mut c = MemoryCache::new(100);
        c.insert("a", 1, 40).unwrap();
        c.insert("b", 2, 40).unwrap();
        assert_eq!(c.get("a"), Some(&1)); // "b" is now the oldest
        let ev = c.insert("c", 3, 40).unwrap();
        assert_eq!(ev, vec![("b", 2)]);
        assert!(c.contains("a") && c.contains("c") && !c.contains("b"));
        assert_eq!(c.used(), 80);
        assert_eq!(c.stats(), CacheStats { hits: 1, misses: 0, evictions: 1 });
    }

    #[test]
    fn pinned_entries_survive() {
        let mut c = MemoryCache::new(100);
        c.insert(1, "gpu", 60).unwrap();
        c.insert(2, "x", 30).unwrap();
        assert!(c.pin(&1));
        let ev = c.insert(3, "y", 30).unwrap();
        assert_eq!(ev, vec![(2, "x")], "the pinned oldest entry is skipped");
        assert_eq!(c.insert(4, "z", 50), Err(InsertError::PinnedFull));
        assert!(c.unpin(&1));
        assert!(!c.unpin(&1));
        assert!(c.insert(4, "z", 50).is_ok());
        assert!(!c.contains(&1));
    }

    #[test]
    fn replace_remove_and_limits() {
        let mut c = MemoryCache::new(10);
        assert_eq!(c.insert("big", 0, 11), Err(InsertError::TooLarge));
        c.insert("k", 1, 4).unwrap();
        c.insert("k", 2, 6).unwrap();
        assert_eq!(c.len(), 1);
        assert_eq!(c.used(), 6);
        assert_eq!(c.get("k"), Some(&2));
        assert_eq!(c.get("nope"), None);
        assert_eq!(c.remove("k"), Some(2));
        assert!(c.is_empty() && c.used() == 0);
        assert_eq!(c.stats().misses, 1);
    }

    #[test]
    fn pinned_bytes_follow_nested_pins_replacement_and_removal() {
        let mut c = MemoryCache::new(100);
        assert_eq!(c.pinned_bytes, 0);
        assert!(!c.pin(&"missing"));
        assert!(!c.unpin(&"missing"));
        c.insert("a", 1, 40).unwrap();
        c.insert("b", 2, 20).unwrap();
        assert!(c.pin(&"a") && c.pin(&"a"));
        assert_eq!(c.pinned_bytes, 40);
        assert!(c.unpin(&"a"));
        assert_eq!(c.pinned_bytes, 40);
        assert!(c.unpin(&"a"));
        assert_eq!(c.pinned_bytes, 0);
        assert!(!c.unpin(&"a"));
        assert!(c.pin(&"a"));
        c.insert("a", 3, 30).unwrap();
        assert_eq!(c.pinned_bytes, 30);
        assert_eq!(c.insert("c", 4, 60).unwrap(), vec![("b", 2)]);
        assert_eq!(c.pinned_bytes, 30);
        assert_eq!(c.remove("a"), Some(3));
        assert_eq!(c.pinned_bytes, 0);
        c.insert("zero", 5, 0).unwrap();
        assert!(c.pin(&"zero"));
        assert_eq!(c.pinned_bytes, 0);
        assert_eq!(c.remove("zero"), Some(5));
        assert_eq!(c.pinned_bytes, 0);
    }

    #[test]
    fn rejected_replacements_keep_existing_cache_semantics() {
        let mut c = MemoryCache::new(10);
        c.insert("a", 1, 4).unwrap();
        c.insert("b", 2, 6).unwrap();
        c.pin(&"a");
        c.pin(&"b");
        assert_eq!(c.insert("a", 3, 11), Err(InsertError::TooLarge));
        assert_eq!(c.get("a"), Some(&1));
        assert_eq!(c.pinned_bytes, 10);
        // Existing semantics remove a replaced key before a PinnedFull refusal.
        assert_eq!(c.insert("a", 3, 5), Err(InsertError::PinnedFull));
        assert!(!c.contains("a"));
        assert_eq!(c.pinned_bytes, 6);
        assert_eq!(c.used(), 6);
        c.insert("a", 4, 4).unwrap();
        assert_eq!(c.pinned_bytes, 6);
        assert!(c.unpin(&"b"));
        assert_eq!(c.pinned_bytes, 0);
    }

    #[test]
    fn pinned_counter_matches_live_nodes_during_mixed_operations() {
        let mut c = MemoryCache::new(500);
        let mut seed = 0x2545_f491_u32;
        let mut rnd = |n: u32| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed % n
        };
        for _ in 0..20_000 {
            let key = rnd(64);
            match rnd(5) {
                0 => {
                    let _ = c.insert(key, key, rnd(600) as usize);
                }
                1 => {
                    c.pin(&key);
                }
                2 => {
                    c.unpin(&key);
                }
                3 => {
                    c.remove(&key);
                }
                _ => {
                    c.get(&key);
                }
            }
            let live = c.nodes.iter().filter_map(Option::as_ref);
            assert_eq!(
                c.pinned_bytes,
                live.clone().filter(|node| node.pins > 0).map(|node| node.bytes).sum::<usize>()
            );
            assert_eq!(c.used(), live.map(|node| node.bytes).sum::<usize>());
            assert!(c.pinned_bytes <= c.used() && c.used() <= c.budget());
        }
    }

    /// Long random workload checked against a simple reference model.
    #[test]
    fn matches_reference_model() {
        let mut c = MemoryCache::new(500);
        let mut model: Vec<(u32, usize)> = Vec::new(); // most recent last
        let mut seed = 0x2545_f491_u32;
        let mut rnd = |n: u32| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed % n
        };
        for _ in 0..20_000 {
            let key = rnd(64);
            if rnd(3) == 0 {
                let size = 1 + rnd(120) as usize;
                c.insert(key, key * 2, size).unwrap();
                model.retain(|e| e.0 != key);
                model.push((key, size));
                while model.iter().map(|e| e.1).sum::<usize>() > 500 {
                    model.remove(0);
                }
            } else {
                let hit = c.get(&key).copied();
                let pos = model.iter().position(|e| e.0 == key);
                assert_eq!(hit.is_some(), pos.is_some());
                if let Some(p) = pos {
                    assert_eq!(hit, Some(key * 2));
                    let e = model.remove(p);
                    model.push(e);
                }
            }
            assert_eq!(c.len(), model.len());
            assert_eq!(c.used(), model.iter().map(|e| e.1).sum::<usize>());
        }
    }
}
