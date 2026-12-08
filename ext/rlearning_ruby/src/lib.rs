use magnus::{Error, RArray, Ruby, function, prelude::*};
use rlearningruby::ReturnError;

fn discounted_returns(ruby: &Ruby, rewards: RArray, gamma: f64) -> Result<RArray, Error> {
    let rewards = rewards.to_vec::<f64>()?;
    let returns = rlearningruby::discounted_returns(&rewards, gamma).map_err(|error| {
        let exception = match error {
            ReturnError::InvalidDiscount | ReturnError::NonFiniteReward { .. } => {
                ruby.exception_arg_error()
            }
            ReturnError::NonFiniteReturn { .. } => ruby.exception_range_error(),
        };
        Error::new(exception, error.to_string())
    })?;
    Ok(ruby.ary_from_vec(returns))
}

#[magnus::init]
fn init(ruby: &Ruby) -> Result<(), Error> {
    let module = ruby.define_module("RLearningRuby")?;
    let native = module.define_module("Native")?;
    native.define_singleton_method("discounted_returns", function!(discounted_returns, 2))?;
    Ok(())
}
