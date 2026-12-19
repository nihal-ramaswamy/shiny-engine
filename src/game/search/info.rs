use std::{cmp::max, sync::atomic::Ordering, time::Instant};

use crate::{
    dto::move_list::MoveList,
    game::{position::Position, search::search::Search},
    utils::consts::{MATE_VALUE, MAX_PLY},
};

impl Search {
    fn pv_dfs(&self, depth: u8, pos: &mut Position, move_list: &mut MoveList) {
        if depth == 0 {
            return;
        }
        let entry = self.transposition_table.tt_probe(pos.hash);
        if entry.key() != pos.hash {
            return;
        }

        let Some(best_move) = entry.best_move() else {
            return;
        };

        if pos.get_legal_moves().contains(&best_move) {
            let undo_move = pos.make_move(best_move, false);
            move_list.push(best_move);
            self.pv_dfs(depth - 1, pos, move_list);
            pos.unmake_move(undo_move);
        }
    }

    pub(super) fn get_info(
        &mut self,
        depth: u8,
        score: i32,
        start: Instant,
        pos: &mut Position,
    ) -> String {
        self.flush_nodes();

        let (score_type, score_value) = if score > MATE_VALUE - MAX_PLY {
            ("mate", (MATE_VALUE - score + 1) / 2)
        } else if score < -MATE_VALUE + MAX_PLY {
            ("mate", -((MATE_VALUE + score) / 2))
        } else {
            ("cp", score)
        };
        let nodes = self.shared_nodes.load(Ordering::Relaxed);
        let ms = start.elapsed().as_millis();
        let nps = (nodes as u128 * 1000) / max(ms, 1);

        // PV capped to depth 10
        let mut move_list: MoveList = MoveList::new();
        self.pv_dfs(10, pos, &mut move_list);
        let pv: String = move_list
            .as_slice()
            .iter()
            .map(|m| m.to_uci().unwrap())
            .collect::<Vec<_>>()
            .join(" ");

        let line = format!(
            "info depth {depth} score {score_type} {score_value} nodes {nodes} nps {nps} time {ms} pv {pv}"
        );
        line
    }
}
