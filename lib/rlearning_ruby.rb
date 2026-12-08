# frozen_string_literal: true

require_relative 'rlearning_ruby/version'
require 'rlearning_ruby/rlearning_ruby'

module RLearningRuby
  private_constant :Native
  F32_MAX = ((2**24) - 1) * (2.0**104)
  private_constant :F32_MAX

  def self.discounted_returns(rewards, gamma:)
    Native.discounted_returns(rewards, gamma)
  end

  # Reads one reward vector to host memory and uploads the result to the same device.
  def self.discounted_tensor_returns(rewards, gamma:)
    raise LoadError, "require 'neural_ruby' first" unless defined?(::NeuralRuby::Tensor)

    unless rewards.is_a?(::NeuralRuby::Tensor) && rewards.dtype == :f32 && rewards.shape.size == 1
      raise ArgumentError, 'rewards must be a one-dimensional NeuralRuby f32 tensor'
    end

    values = discounted_returns(rewards.to_a, gamma: gamma)
    raise RangeError, 'discounted return is outside the NeuralRuby f32 range' if values.any? { |v| v.abs > F32_MAX }

    ::NeuralRuby.tensor(values, dtype: :f32, device: rewards.device)
  end
end
