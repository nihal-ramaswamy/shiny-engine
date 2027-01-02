use crate::game::{
    evaluation::{linear::LinearNet, pesto::EvaluatePesto},
    position::Position,
};

pub trait Evaluate: Send + Sync {
    fn evaluate(&self, pos: &Position) -> i32;
}

#[derive(Debug)]
pub enum Evaluator {
    Pesto(EvaluatePesto),
    Linear(LinearNet),
}

impl Evaluator {
    pub fn evaluate(&self, pos: &Position) -> i32 {
        match self {
            Evaluator::Pesto(e) => e.evaluate(pos),
            Evaluator::Linear(e) => e.evaluate(pos),
        }
    }
}
