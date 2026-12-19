use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
};

use crate::{
    dto::{go_params::SearchLimits, moves::Move, transposition_table::TranspositionTable},
    game::{position::Position, search::search::Search},
};

pub struct SearchPool {
    searches: Vec<Search>,
    transposition_table: Arc<TranspositionTable>,
    nodes: Arc<AtomicU64>,
}

impl Default for SearchPool {
    fn default() -> Self {
        let tt = Arc::new(TranspositionTable::default());
        let nodes = Arc::new(AtomicU64::new(0));
        Self {
            searches: vec![Search::with_tt(Arc::clone(&tt), Arc::clone(&nodes))],
            transposition_table: tt,
            nodes,
        }
    }
}

impl SearchPool {
    pub fn set_threads(&mut self, n: usize) {
        let (tt, nodes) = (&self.transposition_table, &self.nodes);
        self.searches.resize_with(n.max(1), || {
            Search::with_tt(Arc::clone(tt), Arc::clone(nodes))
        });
    }
    pub fn clear(&mut self) {
        self.transposition_table.clear();
        for search in &mut self.searches {
            *search = Search::with_tt(
                Arc::clone(&self.transposition_table),
                Arc::clone(&self.nodes),
            );
        }
    }
    pub fn set_hash(&mut self, mb: usize) {
        self.transposition_table = Arc::new(TranspositionTable::with_size_mb(mb));
        for search in &mut self.searches {
            search.transposition_table = Arc::clone(&self.transposition_table);
        }
    }

    pub fn bench(&mut self, depth: u8) {
        self.searches[0].search_benchmark(depth);
    }

    pub fn go(
        &mut self,
        pos: &Position,
        limits: &SearchLimits,
        stop: &Arc<AtomicBool>,
    ) -> (Option<Move>, i32) {
        self.nodes.store(0, Ordering::Relaxed);
        self.transposition_table.new_search();
        let helper_limits = SearchLimits::infinite(limits.start_time);
        let (main, helpers) = self.searches.split_first_mut().unwrap();

        thread::scope(|s| {
            for helper in helpers.iter_mut() {
                let mut pos = pos.clone();
                let (limits, stop) = (&helper_limits, stop);
                s.spawn(move || helper.search(&mut pos, limits, stop, false));
            }
            let result = main.search(&mut pos.clone(), limits, stop, true);
            stop.store(true, Ordering::Relaxed);
            result
        })
    }
}
