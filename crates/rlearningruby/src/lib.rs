//! CPU reinforcement learning primitives for NeuralRuby.

mod application;

pub use application::{NEURALRUBY_EXECUTABLE, NeuralRubyApplication};
use std::{error::Error, fmt};

/// Input or arithmetic failure when computing returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReturnError {
    InvalidDiscount,
    NonFiniteReward { index: usize },
    NonFiniteReturn { index: usize },
}

impl fmt::Display for ReturnError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDiscount => write!(formatter, "gamma must be finite and in [0, 1]"),
            Self::NonFiniteReward { index } => write!(formatter, "reward {index} must be finite"),
            Self::NonFiniteReturn { index } => {
                write!(formatter, "return at index {index} overflowed")
            }
        }
    }
}

impl Error for ReturnError {}

/// Computes reward-to-go for one complete episode, in input order.
///
/// The terminal continuation value is zero. Empty episodes return an empty vector.
/// Returns an error for an invalid discount, non-finite rewards or overflow.
pub fn discounted_returns(rewards: &[f64], gamma: f64) -> Result<Vec<f64>, ReturnError> {
    if !gamma.is_finite() || !(0.0..=1.0).contains(&gamma) {
        return Err(ReturnError::InvalidDiscount);
    }

    let mut returns = vec![0.0; rewards.len()];
    let mut future = 0.0;
    for (index, &reward) in rewards.iter().enumerate().rev() {
        if !reward.is_finite() {
            return Err(ReturnError::NonFiniteReward { index });
        }
        future = reward + gamma * future;
        if !future.is_finite() {
            return Err(ReturnError::NonFiniteReturn { index });
        }
        returns[index] = future;
    }
    Ok(returns)
}

#[cfg(test)]
mod tests {
    use super::{ReturnError, discounted_returns};

    #[test]
    fn computes_reward_to_go() {
        assert_eq!(
            discounted_returns(&[1.0, 2.0, 3.0], 0.5).unwrap(),
            [2.75, 3.5, 3.0]
        );
    }

    #[test]
    fn handles_empty_episodes_and_discount_endpoints() {
        assert!(discounted_returns(&[], 1.0).unwrap().is_empty());
        assert_eq!(discounted_returns(&[-1.0, 2.0], 0.0).unwrap(), [-1.0, 2.0]);
        assert_eq!(discounted_returns(&[-1.0, 2.0], 1.0).unwrap(), [1.0, 2.0]);
    }

    #[test]
    fn rejects_invalid_discount() {
        for gamma in [-0.1, 1.1, f64::NAN, f64::INFINITY] {
            assert_eq!(
                discounted_returns(&[], gamma),
                Err(ReturnError::InvalidDiscount)
            );
        }
    }

    #[test]
    fn rejects_non_finite_rewards_and_overflow() {
        assert_eq!(
            discounted_returns(&[1.0, f64::NAN], 0.5),
            Err(ReturnError::NonFiniteReward { index: 1 })
        );
        assert_eq!(
            discounted_returns(&[f64::MAX, f64::MAX], 1.0),
            Err(ReturnError::NonFiniteReturn { index: 0 })
        );
    }
}
